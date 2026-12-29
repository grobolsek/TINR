//! Killed enemies that come back.

use serde::Deserialize;
use tinr_engine::prelude::*;

use super::load::FromLevel;

/// On an enemy: when it is killed, a new `prefab` comes in at `at`, which comes back
/// in the same way. An enemy without it stays dead.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Respawns {
    pub prefab: String,
    pub at: Vec2,
}

/// Handler for "Killed": a new enemy comes in, if the killed one Respawns.
pub fn spawn_next(world: &mut World, ev: &mut GameEvent) {
    let Some(killed) = ev.target else { return };
    let Some(respawns) = world.get::<Respawns>(killed).cloned() else { return };
    match spawn_prefab(world, &respawns.prefab, Some(respawns.at)) {
        Ok(e) => {
            world.entity_mut(e).insert((FromLevel, respawns));
        }
        Err(e) => world.resource_mut::<Log>().error(e.to_string()),
    }
}
