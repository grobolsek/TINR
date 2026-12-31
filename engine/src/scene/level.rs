//! Levels: lists of prefabs to spawn, each with a position, a size and changed
//! components.
//!
//! ```yaml
//! spawns:
//!   - {prefab: player, at: [0, 120]}
//!   - {prefab: world/wall, at: [0, 285], size: [800, 30]}
//!   - {prefab: world/wall, at: [0, 0], components: {Sprite: {color: [200, 0, 0]}}}
//! ```

use std::collections::HashSet;

use bevy_ecs::prelude::*;

use crate::Vec2;
use crate::assets::server::Assets;
use crate::data::de::from_data;
use crate::data::settings::SettingsFiles;
use crate::data::tree::{Data, DataError, DataKind, Key};
use crate::graphics::animation::{check_animator, read_animations};
use crate::graphics::atlas::{atlas, check_sprite};
use crate::input::actions::{INPUTS, read_bindings};
use crate::scene::prefab::{
    Prefab, build_overrides, merge, merged_over, prefab, prefab_named, spawn_prefab_with,
};

/// One entry of `spawns:`, checked.
pub struct SpawnSpec {
    pub prefab: String,
    pub at: Option<Vec2>,
    pub components: Option<Data>,
}

const SPAWN_KEYS: [&str; 4] = ["at", "components", "prefab", "size"];

/// Reads the level `key` (levels/key.yaml) and checks every entry: the prefab
/// exists and compiles, `at` and `size` are [x, y], the changed components are valid.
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
        let components = changed_components(&compiled, item)?;
        if let Some(overrides) = &components {
            build_overrides(world, &compiled, overrides)?;
            for (k, v) in overrides.map("components")? {
                if k.name == "Sprite" {
                    let merged = merged_over(&compiled.components, k, v);
                    check_sprite(world, &merged)?;
                }
            }
        }
        specs.push(SpawnSpec { prefab: compiled.key.clone(), at, components });
    }
    Ok(specs)
}

/// The components an entry changes: its `components:`, plus its `size:` as the
/// size of the prefab's Sprite and of its Collider, whichever it has, so that what
/// you see and what you bump into cannot differ. A size in `components:` wins.
fn changed_components(prefab: &Prefab, item: &Data) -> Result<Option<Data>, DataError> {
    let components = item.get("components").cloned();
    let Some(size) = item.get("size") else { return Ok(components) };
    from_data::<Vec2>(size)?; // two numbers, or an error at this line

    let key = |name: &str| Key { name: name.to_string(), loc: size.loc.clone() };
    let map = |entries| Data { kind: DataKind::Map(entries), loc: size.loc.clone() };
    let sized: Vec<(Key, Data)> = ["Collider", "Sprite"]
        .into_iter()
        .filter(|name| prefab.components.contains_key(*name))
        .map(|name| (key(name), map(vec![(key("size"), size.clone())])))
        .collect();
    if sized.is_empty() {
        let msg = format!("size: '{}' has no Sprite and no Collider", prefab.key);
        return Err(DataError::new(&size.loc, msg));
    }
    Ok(Some(match components {
        Some(components) => merge(&map(sized), &components),
        None => map(sized),
    }))
}

/// Spawns a level. Every entry is checked before the first one is spawned, so a
/// mistake leaves the world as it was. Returns the spawned entities, in order.
pub fn load_level(world: &mut World, key: &str) -> Result<Vec<Entity>, DataError> {
    let specs = level(world, key)?;
    specs.iter().map(|s| spawn_prefab_with(world, &s.prefab, s.at, s.components.as_ref())).collect()
}

/// Checks every atlas, every animation, every prefab (and the pictures and clips
/// it names), every level, the key bindings and the settings. Returns how many files
/// were checked and every mistake found, not just the first (R7).
pub fn check_all(world: &mut World) -> (usize, Vec<DataError>) {
    let assets = world.resource::<Assets>();
    let atlases = assets.keys("atlases");
    let animations = assets.keys("animations");
    let prefabs = assets.keys("prefabs");
    let levels = assets.keys("levels");
    let inputs = assets.keys(INPUTS);
    let settings = world.resource::<SettingsFiles>().0.clone();
    let mut errors = Vec::new();
    for key in &atlases {
        errors.extend(atlas(world, key).err());
    }
    let clips = read_animations(world).map_err(|e| errors.push(e)).ok();
    for key in &prefabs {
        match prefab(world, key) {
            Ok(compiled) => {
                if let Some((_, sprite)) = compiled.components.get("Sprite") {
                    errors.extend(check_sprite(world, sprite).err());
                }
                if let (Some(clips), Some((_, animator))) =
                    (&clips, compiled.components.get("Animator"))
                {
                    errors.extend(check_animator(clips, animator).err());
                }
            }
            Err(e) => errors.push(e),
        }
    }
    for key in &levels {
        errors.extend(level(world, key).err());
    }
    for file in &inputs {
        errors.extend(read_bindings(world, file).err()); // also those nobody extends now
    }
    for (files, check) in &settings {
        errors.extend(check(world, files).err());
    }
    // A broken prefab also breaks every level that uses it: report it once.
    let mut seen = HashSet::new();
    errors.retain(|e| seen.insert(e.to_string()));
    let of_entities = atlases.len() + animations.len() + prefabs.len() + levels.len();
    (of_entities + inputs.len() + settings.len(), errors)
}
