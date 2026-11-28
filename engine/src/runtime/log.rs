//! The engine's log: errors it recovered from, warnings and notes. It is a
//! resource, so tests and the debug overlay can read it; `echo` also prints
//! every line to the terminal.

use std::collections::VecDeque;
use std::fmt;

use bevy_ecs::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Warn,
    Error,
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Level::Info => "info",
            Level::Warn => "warn",
            Level::Error => "error",
        })
    }
}

#[derive(Debug, Clone)]
pub struct LogLine {
    pub tick: u64,
    pub level: Level,
    pub text: String,
}

impl fmt::Display for LogLine {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}] {}: {}", self.tick, self.level, self.text)
    }
}

/// The newest lines; older ones are dropped.
const MAX_LINES: usize = 3000;

#[derive(Resource, Debug, Default)]
pub struct Log {
    pub lines: VecDeque<LogLine>,
    /// Errors so far, including those already dropped from `lines`.
    pub errors: u32,
    /// The tick new lines are stamped with; `App::tick` keeps it current.
    pub tick: u64,
    /// Also print every line to stderr.
    pub echo: bool,
}

impl Log {
    pub fn info(&mut self, text: impl Into<String>) {
        self.add(Level::Info, text.into());
    }

    pub fn warn(&mut self, text: impl Into<String>) {
        self.add(Level::Warn, text.into());
    }

    pub fn error(&mut self, text: impl Into<String>) {
        self.errors += 1;
        self.add(Level::Error, text.into());
    }

    fn add(&mut self, level: Level, text: String) {
        let line = LogLine { tick: self.tick, level, text };
        if self.echo {
            eprintln!("{line}");
        }
        if self.lines.len() == MAX_LINES {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
    }

    /// The lines of one level (or all of them), one per line.
    pub fn text(&self, level: Option<Level>) -> String {
        let lines = self.lines.iter().filter(|l| level.is_none_or(|lv| l.level == lv));
        lines.map(|l| l.to_string()).collect::<Vec<_>>().join("\n")
    }
}

/// "sun#12v0": an entity's Name and its id, for logs and debug output.
pub fn label(world: &World, e: Entity) -> String {
    label_with(world.get::<Name>(e), e)
}

/// The same, for systems that have a `Query<&Name>` instead of the World.
pub fn label_with(name: Option<&Name>, e: Entity) -> String {
    match name {
        Some(name) if !name.as_str().is_empty() => format!("{name}#{e}"),
        _ => format!("#{e}"),
    }
}
