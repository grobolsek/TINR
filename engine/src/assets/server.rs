//! The asset server: finds data files by path ("prefabs/enemies/grunt" is
//! prefabs/enemies/grunt.yaml under the data folder), parses each file once,
//! and remembers when it was read, so that changed files can be reloaded.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use bevy_ecs::prelude::*;

use crate::data::tree::{Data, DataError, parse_yaml};

/// Parsed files, by path without ".yaml".
pub type ParsedFiles = HashMap<String, Arc<Data>>;

#[derive(Resource, Default)]
pub struct Assets {
    /// The data folder. None for an App that only uses files added in code.
    pub root: Option<PathBuf>,
    /// Files added in code (tests, generated content), by path without ".yaml".
    memory: HashMap<String, String>,
    parsed: ParsedFiles,
    /// When each file that was asked for was last modified; None if it was not there.
    modified: HashMap<PathBuf, Option<SystemTime>>,
}

impl Assets {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: Some(root.into()), ..Default::default() }
    }

    /// A file that exists only in memory: `assets.add("prefabs/wall", "name: Wall")`.
    pub fn add(&mut self, path: &str, text: &str) {
        self.memory.insert(path.to_string(), text.to_string());
        self.parsed.remove(path);
    }

    /// The parsed file at `path` ("prefabs/player"), read and parsed only once.
    pub fn load(&mut self, path: &str) -> Result<Arc<Data>, DataError> {
        if let Some(data) = self.parsed.get(path) {
            return Ok(data.clone());
        }
        let name = format!("{path}.yaml"); // what errors show
        let text = match self.memory.get(path) {
            Some(text) => text.clone(),
            None => {
                let file = self.file(path).ok_or_else(|| not_found(&name))?;
                // Noted before reading: a save in between is then seen as a change.
                // Missing files are noted too, so that creating one is a change.
                self.modified.insert(file.clone(), modified_time(&file));
                std::fs::read_to_string(&file).map_err(|_| not_found(&name))?
            }
        };
        let data = Arc::new(parse_yaml(&text, &name)?);
        self.parsed.insert(path.to_string(), data.clone());
        Ok(data)
    }

    /// Whether the file at `path` exists, in memory or on disk.
    pub fn exists(&self, path: &str) -> bool {
        self.memory.contains_key(path) || self.file(path).is_some_and(|f| f.is_file())
    }

    /// Every file in a folder and its subfolders, as paths without ".yaml", sorted.
    pub fn keys(&self, folder: &str) -> Vec<String> {
        let mut keys = BTreeSet::new();
        let prefix = format!("{folder}/");
        for path in self.memory.keys() {
            if let Some(key) = path.strip_prefix(&prefix) {
                keys.insert(key.to_string());
            }
        }
        if let Some(root) = &self.root {
            let dir = root.join(folder);
            collect_yaml(&dir, &dir, &mut keys);
        }
        keys.into_iter().collect()
    }

    /// The files that changed, appeared or disappeared on disk since they were
    /// last looked at, relative to the data folder. Each change is returned once.
    pub fn take_changed(&mut self) -> Vec<String> {
        let mut changed = Vec::new();
        for (file, last) in &mut self.modified {
            let now = modified_time(file);
            if now != *last {
                *last = now;
                let rel = self.root.as_ref().and_then(|root| file.strip_prefix(root).ok());
                changed.push(rel.unwrap_or(file).to_string_lossy().replace('\\', "/"));
            }
        }
        changed.sort();
        changed
    }

    /// Takes the parsed files out, so the next `load` reads from disk again.
    pub fn take_parsed(&mut self) -> ParsedFiles {
        std::mem::take(&mut self.parsed)
    }

    /// Puts parsed files back: a reload that failed.
    pub fn restore_parsed(&mut self, parsed: ParsedFiles) {
        self.parsed = parsed;
    }

    /// Where `path` is on disk, whether or not it exists.
    fn file(&self, path: &str) -> Option<PathBuf> {
        Some(self.root.as_ref()?.join(format!("{path}.yaml")))
    }
}

fn modified_time(file: &Path) -> Option<SystemTime> {
    std::fs::metadata(file).and_then(|m| m.modified()).ok()
}

fn not_found(name: &str) -> DataError {
    DataError { loc: None, msg: format!("file not found: {name}") }
}

/// Adds "sub/name" for every .yaml file below `dir`.
fn collect_yaml(base: &Path, dir: &Path, keys: &mut BTreeSet<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_yaml(base, &path, keys);
        } else if path.extension().is_some_and(|ext| ext == "yaml") {
            let rel = path.strip_prefix(base).unwrap().with_extension("");
            keys.insert(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}
