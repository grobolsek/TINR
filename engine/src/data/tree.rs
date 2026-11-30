//! Data files: YAML read into a tree that remembers, for every value, the file
//! and line it came from. An error found much later (an unknown component, a
//! typo in a field name) can then point at the exact line (R7).

use std::fmt;
use std::sync::Arc;

use saphyr::{LoadableYamlNode, MarkedYamlOwned, ScalarOwned, YamlDataOwned};

/// Where a value came from: `prefabs/player.yaml:12`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Loc {
    pub file: Arc<str>,
    pub line: u32,
}

impl fmt::Display for Loc {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.file, self.line)
    }
}

/// A problem in a data file. Displays as "file:line: message".
#[derive(Debug, Clone, PartialEq)]
pub struct DataError {
    pub loc: Option<Loc>,
    pub msg: String,
}

impl DataError {
    pub fn new(loc: &Loc, msg: impl Into<String>) -> Self {
        Self { loc: Some(loc.clone()), msg: msg.into() }
    }

    /// Gives the error a location if it has none yet, so the innermost one wins.
    pub fn at(mut self, loc: &Loc) -> Self {
        if self.loc.is_none() {
            self.loc = Some(loc.clone());
        }
        self
    }
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.loc {
            Some(loc) => write!(f, "{loc}: {}", self.msg),
            None => f.write_str(&self.msg),
        }
    }
}

impl std::error::Error for DataError {}

/// One value of a data file, with its location.
#[derive(Debug, Clone, PartialEq)]
pub struct Data {
    pub kind: DataKind,
    pub loc: Loc,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DataKind {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    List(Vec<Data>),
    /// In file order; every key keeps its own line.
    Map(Vec<(Key, Data)>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    pub name: String,
    pub loc: Loc,
}

impl Data {
    /// For error messages: "a list", "text", ...
    pub fn type_name(&self) -> &'static str {
        match self.kind {
            DataKind::Null => "nothing",
            DataKind::Bool(_) => "true/false",
            DataKind::Int(_) | DataKind::Float(_) => "a number",
            DataKind::Str(_) => "text",
            DataKind::List(_) => "a list",
            DataKind::Map(_) => "a mapping",
        }
    }

    pub fn is_null(&self) -> bool {
        self.kind == DataKind::Null
    }

    pub fn as_str(&self) -> Option<&str> {
        match &self.kind {
            DataKind::Str(s) => Some(s),
            _ => None,
        }
    }

    /// Integers count as numbers too: `radius: 12` is 12.0.
    pub fn as_f64(&self) -> Option<f64> {
        match self.kind {
            DataKind::Int(i) => Some(i as f64),
            DataKind::Float(f) => Some(f),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[Data]> {
        match &self.kind {
            DataKind::List(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_map(&self) -> Option<&[(Key, Data)]> {
        match &self.kind {
            DataKind::Map(entries) => Some(entries),
            _ => None,
        }
    }

    /// The value under `key`, if this is a mapping that has it.
    pub fn get(&self, key: &str) -> Option<&Data> {
        self.as_map()?.iter().find(|(k, _)| k.name == key).map(|(_, v)| v)
    }

    /// The entries of a mapping, or an error that says what `what` should be.
    pub fn map(&self, what: &str) -> Result<&[(Key, Data)], DataError> {
        self.as_map().ok_or_else(|| self.expected(what, "a mapping"))
    }

    pub fn list(&self, what: &str) -> Result<&[Data], DataError> {
        self.as_list().ok_or_else(|| self.expected(what, "a list"))
    }

    pub fn str(&self, what: &str) -> Result<&str, DataError> {
        self.as_str().ok_or_else(|| self.expected(what, "text"))
    }

    /// The entries of a mapping that may only have these keys: a misspelled key
    /// is an error at its line, not silently ignored.
    pub fn map_of(&self, what: &str, allowed: &[&str]) -> Result<&[(Key, Data)], DataError> {
        let entries = self.map(what)?;
        for (key, _) in entries {
            if !allowed.contains(&key.name.as_str()) {
                let msg = format!("unknown key '{}' (allowed: {})", key.name, allowed.join(", "));
                return Err(DataError::new(&key.loc, msg));
            }
        }
        Ok(entries)
    }

    fn expected(&self, what: &str, wanted: &str) -> DataError {
        DataError::new(&self.loc, format!("{what}: expected {wanted}, got {}", self.type_name()))
    }
}

/// Reads YAML text. `file` is the name errors will show.
pub fn parse_yaml(text: &str, file: &str) -> Result<Data, DataError> {
    let file: Arc<str> = file.into();
    let docs = MarkedYamlOwned::load_from_str(text).map_err(|e| DataError {
        loc: Some(Loc { file: file.clone(), line: e.marker().line() as u32 }),
        msg: format!("YAML syntax: {}", e.info()),
    })?;
    match docs.into_iter().next() {
        Some(doc) => convert(doc, &file),
        None => Ok(Data { kind: DataKind::Null, loc: Loc { file, line: 1 } }), // an empty file
    }
}

/// saphyr's tree to ours, keeping each node's line.
fn convert(node: MarkedYamlOwned, file: &Arc<str>) -> Result<Data, DataError> {
    let loc = Loc { file: file.clone(), line: node.span.start.line() as u32 };
    let kind = match node.data {
        YamlDataOwned::Value(scalar) => match scalar {
            ScalarOwned::Null => DataKind::Null,
            ScalarOwned::Boolean(b) => DataKind::Bool(b),
            ScalarOwned::Integer(i) => DataKind::Int(i),
            ScalarOwned::FloatingPoint(f) => DataKind::Float(f.0),
            ScalarOwned::String(s) => DataKind::Str(s),
        },
        YamlDataOwned::Representation(text, _, _) => DataKind::Str(text),
        YamlDataOwned::Sequence(items) => DataKind::List(
            items.into_iter().map(|item| convert(item, file)).collect::<Result<_, _>>()?,
        ),
        YamlDataOwned::Mapping(entries) => {
            let mut map = Vec::with_capacity(entries.len());
            for (key, value) in entries {
                let key_loc = Loc { file: file.clone(), line: key.span.start.line() as u32 };
                let name = match key.data {
                    YamlDataOwned::Value(ScalarOwned::String(s)) => s,
                    YamlDataOwned::Value(ScalarOwned::Integer(i)) => i.to_string(),
                    _ => return Err(DataError::new(&key_loc, "a key must be a name")),
                };
                map.push((Key { name, loc: key_loc }, convert(value, file)?));
            }
            DataKind::Map(map)
        }
        YamlDataOwned::Tagged(..) | YamlDataOwned::Alias(_) => {
            return Err(DataError::new(&loc, "YAML tags (!x) and aliases (*x) are not supported"));
        }
        YamlDataOwned::BadValue => return Err(DataError::new(&loc, "unreadable value")),
    };
    Ok(Data { kind, loc })
}
