//! Levels: lists of prefabs to spawn, each with a position and changed components.
//!
//! ```yaml
//! spawns:
//!   - {prefab: player, at: [0, 120]}
//!   - {prefab: world/wall, at: [0, 285], components: {Sprite: {size: [800, 30]}}}
//! ```

use std::collections::HashSet;

use bevy_ecs::prelude::*;

use crate::Vec2;
use crate::assets::server::Assets;
use crate::data::de::from_data;
use crate::data::tree::{Data, DataError};
use crate::input::actions::read_bindings;
use crate::scene::prefab::{build_overrides, prefab, prefab_named, spawn_prefab_with};

/// One entry of `spawns:`, checked.
pub struct SpawnSpec {
    pub prefab: String,
    pub at: Option<Vec2>,
    pub components: Option<Data>,
}

const SPAWN_KEYS: [&str; 3] = ["at", "components", "prefab"];

/// Reads the level `key` (levels/key.yaml) and checks every entry: the prefab
/// exists and compiles, `at` is [x, y], the changed components are valid.
/// Nothing is spawned.
pub fn level(world: &mut World, key: &str) -> Result<Vec<SpawnSpec>, DataError> {
    let data = world.resource_mut::<Assets>().load(&format!("levels/{key}"))?;
    data.map_of("level", &["spawns"])?;
    let spawns =
        data.get("spawns").ok_or_else(|| DataError::new(&data.loc, "a level needs 'spawns'"))?;
    let mut specs = Vec::new();
    for item in spawns.list("spawns")? {
        item.map_of("spawn", &SPAWN_KEYS)?;
        let compiled = prefab_named(world, item, "prefab")?;
        let at = item.get("at").map(from_data::<Vec2>).transpose()?;
        let components = item.get("components").cloned();
        if let Some(overrides) = &components {
            build_overrides(world, &compiled, overrides)?;
        }
        specs.push(SpawnSpec { prefab: compiled.key.clone(), at, components });
    }
    Ok(specs)
}

/// Spawns a level. Every entry is checked before the first one is spawned, so a
/// mistake leaves the world as it was. Returns the spawned entities, in order.
pub fn load_level(world: &mut World, key: &str) -> Result<Vec<Entity>, DataError> {
    let specs = level(world, key)?;
    specs.iter().map(|s| spawn_prefab_with(world, &s.prefab, s.at, s.components.as_ref())).collect()
}

/// Checks every prefab, every level and the key bindings. Returns how many files
/// were checked and every mistake found, not just the first (R7).
pub fn check_all(world: &mut World) -> (usize, Vec<DataError>) {
    let assets = world.resource::<Assets>();
    let prefabs = assets.keys("prefabs");
    let levels = assets.keys("levels");
    let has_input = assets.exists("input");
    let mut errors = Vec::new();
    for key in &prefabs {
        errors.extend(prefab(world, key).err());
    }
    for key in &levels {
        errors.extend(level(world, key).err());
    }
    errors.extend(read_bindings(world).err());
    // A broken prefab also breaks every level that uses it: report it once.
    let mut seen = HashSet::new();
    errors.retain(|e| seen.insert(e.to_string()));
    (prefabs.len() + levels.len() + has_input as usize, errors)
}
