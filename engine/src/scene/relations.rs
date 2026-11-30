//! Relationships between entities, the foreign keys of the ECS. A relationship
//! is a component on the source that names one target; bevy keeps the list of
//! sources on the target up to date. The kind also decides what happens to the
//! sources when their target is despawned:
//!
//! - delete (`linked_spawn`): the sources are despawned too, like SQL's ON DELETE CASCADE.
//! - remove (the default): only the relationship goes, like SQL's ON DELETE SET NULL.
//!
//! The hierarchy's `ChildOf` is built into bevy and is a delete kind.

use bevy_ecs::lifecycle::Insert;
use bevy_ecs::prelude::*;
use bevy_ecs::relationship::Relationship;

use crate::runtime::app::{App, Plugin};
use crate::runtime::log::{Log, label_with};

/// This entity belongs to another: a minion to its boss, a turret to its ship.
/// Despawning the owner despawns everything it owns.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
#[relationship(relationship_target = Owns)]
pub struct OwnedBy(pub Entity);

/// On the owner: what it owns. bevy keeps it up to date; never write it yourself.
#[derive(Component, Debug, Default)]
#[relationship_target(relationship = OwnedBy, linked_spawn)]
pub struct Owns(Vec<Entity>);

/// Who caused this entity: the player who fired a rocket. When the player is
/// despawned the rocket keeps flying; only the relationship is removed.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
#[relationship(relationship_target = Instigated)]
pub struct Instigator(pub Entity);

/// On the instigator: what it caused.
#[derive(Component, Debug, Default)]
#[relationship_target(relationship = Instigator)]
pub struct Instigated(Vec<Entity>);

/// Observer: refuses a relationship that would lead back to where it started
/// (a bag inside a bag inside the first bag). It runs right after the insert,
/// removes the new relationship again and logs the loop.
pub fn no_cycles<R: Relationship>(
    insert: On<Insert<R>>,
    links: Query<&R>,
    names: Query<&Name>,
    mut log: ResMut<Log>,
    mut commands: Commands,
) {
    let start = insert.entity;
    let mut path = vec![start];
    let mut next = links.get(start).ok().map(|r| r.get());
    while let Some(e) = next {
        path.push(e);
        if e == start {
            let path: Vec<String> =
                path.iter().map(|&e| label_with(names.get(e).ok(), e)).collect();
            let kind = short_name::<R>();
            log.error(format!("{kind}: cycle {}; relationship removed", path.join(" -> ")));
            commands.entity(start).remove::<R>();
            return;
        }
        // Every insert is checked, so no older loop can exist; the cap is only a guard.
        if path.len() > 10_000 {
            return;
        }
        next = links.get(e).ok().map(|r| r.get());
    }
}

/// "bevy_ecs::hierarchy::ChildOf" -> "ChildOf".
fn short_name<T>() -> &'static str {
    let full = std::any::type_name::<T>();
    full.rsplit("::").next().unwrap_or(full)
}

/// Keeps the engine's acyclic relationships, ChildOf and OwnedBy, free of loops,
/// and lets data files name the engine's relationships.
pub struct RelationsPlugin;

impl Plugin for RelationsPlugin {
    fn build(&self, app: &mut App) {
        app.register_relation::<ChildOf>("ChildOf");
        app.register_relation::<OwnedBy>("OwnedBy");
        app.register_relation::<Instigator>("Instigator");
        app.world.add_observer(no_cycles::<ChildOf>);
        app.world.add_observer(no_cycles::<OwnedBy>);
    }
}
