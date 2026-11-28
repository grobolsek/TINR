//! Gameplay events with names. Data files will react to "Hit" or "Input.fire"
//! by name, which bevy's typed events cannot do, so gameplay events go through
//! this bus. Every event knows its cause: endless chains are cut, and "why did
//! this happen?" can be answered from the history.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::Arc;

use bevy_ecs::prelude::*;
use bevy_ecs::relationship::Relationship;

use crate::data::value::Value;
use crate::runtime::log::{Log, label};

pub type EventId = u64;

/// A chain of causes deeper than this is cut and logged: an event whose
/// handler fires it again would otherwise never end.
pub const MAX_DEPTH: u32 = 16;

/// The newest events are kept, for "why did this happen?".
const HISTORY: usize = 4000;

#[derive(Debug, Clone)]
pub struct GameEvent {
    /// Given by `fire`, counting up from 1.
    pub id: EventId,
    pub name: String,
    /// The entity it happens to, if any.
    pub target: Option<Entity>,
    /// Sorted by key, so printing it is the same on every run.
    pub data: BTreeMap<String, Value>,
    /// The event whose handler fired this one.
    pub cause: Option<EventId>,
    /// The number of causes before it: 0 when a system fired it.
    pub depth: u32,
    /// The entity being visited: the target, then (if the event bubbles) its
    /// parent, the parent's parent...
    pub current: Option<Entity>,
    /// Set by a handler to end the bubbling after the current entity.
    pub stopped: bool,
}

impl GameEvent {
    pub fn new(name: &str) -> Self {
        Self {
            id: 0,
            name: name.to_string(),
            target: None,
            data: BTreeMap::new(),
            cause: None,
            depth: 0,
            current: None,
            stopped: false,
        }
    }

    pub fn on(mut self, target: Entity) -> Self {
        self.target = Some(target);
        self
    }

    pub fn with(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.data.insert(key.to_string(), value.into());
        self
    }

    /// Fired by a handler of `cause`: one level deeper in the chain.
    pub fn caused_by(mut self, cause: &GameEvent) -> Self {
        self.cause = Some(cause.id);
        self.depth = cause.depth + 1;
        self
    }

    /// A data value, or Value::None if the event does not carry it.
    pub fn get(&self, key: &str) -> &Value {
        self.data.get(key).unwrap_or(&NONE)
    }
}

static NONE: Value = Value::None;

/// Runs when an event with its name fires. It gets the whole World, so it can
/// change anything and fire more events.
pub type Handler = Arc<dyn Fn(&mut World, &mut GameEvent) + Send + Sync>;

/// The next entity on a bubbling event's way up: the parent, for ChildOf.
type NextFn = fn(&World, Entity) -> Option<Entity>;

fn next_along<R: Relationship>(world: &World, e: Entity) -> Option<Entity> {
    world.get::<R>(e).map(|r| r.get())
}

#[derive(Resource, Default)]
pub struct EventBus {
    handlers: HashMap<String, Vec<Handler>>,
    bubbling: HashMap<String, NextFn>,
    /// The newest events, oldest first.
    pub history: VecDeque<GameEvent>,
    next_id: EventId,
}

impl EventBus {
    /// `bus.observe("Damaged", |world, ev| ...)`. Handlers run in the order they
    /// were added; the event is `&mut`, so a handler can change it for the next.
    pub fn observe(
        &mut self,
        name: &str,
        handler: impl Fn(&mut World, &mut GameEvent) + Send + Sync + 'static,
    ) {
        self.handlers.entry(name.to_string()).or_default().push(Arc::new(handler));
    }

    /// Events with this name bubble along the relationship R: the handlers run
    /// for the target, then for its R target (the parent, for ChildOf), and so
    /// on up to the root, like a click bubbling up a web page.
    pub fn bubble<R: Relationship>(&mut self, name: &str) {
        self.bubbling.insert(name.to_string(), next_along::<R>);
    }

    /// A past event, if it is still in the history.
    pub fn find(&self, id: EventId) -> Option<&GameEvent> {
        // Ids only grow, so the history is sorted by id.
        let i = self.history.binary_search_by_key(&id, |e| e.id).ok()?;
        self.history.get(i)
    }

    /// The event and its causes, oldest first, one per line.
    pub fn format_chain(&self, world: &World, id: EventId) -> String {
        let mut chain = Vec::new();
        let mut next = self.find(id);
        while let Some(ev) = next {
            chain.push(format_event(world, ev));
            next = ev.cause.and_then(|cause| self.find(cause));
        }
        chain.reverse();
        chain.join("\n")
    }
}

/// "#2   Died -> moon#14v0 (amount=12)", indented by depth.
fn format_event(world: &World, ev: &GameEvent) -> String {
    let indent = "  ".repeat(ev.depth.min(8) as usize);
    let target = ev.target.map_or("-".to_string(), |e| label(world, e));
    let data: Vec<String> = ev
        .data
        .iter()
        .map(|(key, value)| match value {
            Value::Entity(e) => format!("{key}={}", label(world, *e)),
            value => format!("{key}={value}"),
        })
        .collect();
    let data = if data.is_empty() { String::new() } else { format!(" ({})", data.join(", ")) };
    format!("#{} {indent}{} -> {target}{data}", ev.id, ev.name)
}

/// Fires an event now: every handler for its name runs, in the order they were
/// added, for the target and, if the event bubbles, for each entity above it.
/// Returns the event's id, or None if its chain of causes is too deep (then the
/// chain is logged and nothing runs).
pub fn fire(world: &mut World, mut ev: GameEvent) -> Option<EventId> {
    if ev.depth > MAX_DEPTH {
        let bus = world.resource::<EventBus>();
        let chain = ev.cause.map(|cause| bus.format_chain(world, cause)).unwrap_or_default();
        let text =
            format!("event chain deeper than {MAX_DEPTH}, dropped '{}' after:\n{chain}", ev.name);
        world.resource_mut::<Log>().error(text);
        return None;
    }
    let (handlers, next) = {
        let mut bus = world.resource_mut::<EventBus>();
        bus.next_id += 1;
        ev.id = bus.next_id;
        if bus.history.len() == HISTORY {
            bus.history.pop_front();
        }
        bus.history.push_back(ev.clone());
        // Copied out (they are Arcs) so that the handlers can borrow the World.
        let handlers = bus.handlers.get(&ev.name).cloned().unwrap_or_default();
        (handlers, bus.bubbling.get(&ev.name).copied())
    };
    // The entities to visit, decided before any handler runs.
    let mut path = vec![ev.target];
    if let (Some(next), Some(mut at)) = (next, ev.target) {
        // The cap guards against a loop in a relationship that allows them.
        while let Some(up) = next(world, at).filter(|_| path.len() < 1000) {
            path.push(Some(up));
            at = up;
        }
    }
    for at in path {
        ev.current = at;
        for handler in &handlers {
            handler(world, &mut ev);
        }
        if ev.stopped {
            break;
        }
    }
    Some(ev.id)
}

/// Lets a normal system fire events: `commands.fire(GameEvent::new("Hit").on(e))`.
/// The event fires at the next sync point, where its handlers get the World.
pub trait FireExt {
    fn fire(&mut self, ev: GameEvent);
}

impl FireExt for Commands<'_, '_> {
    fn fire(&mut self, ev: GameEvent) {
        self.queue(move |world: &mut World| {
            fire(world, ev);
        });
    }
}
