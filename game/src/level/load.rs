//! Loading the level, and loading it again when its data changes.

use std::path::PathBuf;

use tinr_engine::prelude::*;

use super::score::Score;
use crate::ai::pathfinding::way_map::WayMaps;

/// game/data, found from this crate's folder when it is compiled, so that
/// `cargo run` works from any directory.
pub fn data_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data")
}

/// The level the game plays: "ruins" is levels/ruins.yaml. "room" unless
/// something (main.rs) sets another one.
#[derive(Resource, Debug, Clone)]
pub struct StartLevel(pub String);

impl Default for StartLevel {
    fn default() -> Self {
        Self("room".into())
    }
}

/// On everything the level spawned, so that it can be cleared.
#[derive(Component)]
pub struct FromLevel;

/// System (Startup): spawn the room from its level file.
pub fn start_room(world: &mut World) {
    let level = world.resource::<StartLevel>().0.clone();
    match load_level(world, &level) {
        Ok(spawned) => {
            for e in spawned {
                world.entity_mut(e).insert(FromLevel);
            }
        }
        Err(e) => world.resource_mut::<Log>().error(e.to_string()),
    }
}

/// Handler for "DataReloaded": the room again, from the new data.
pub fn restart_room(world: &mut World, _: &mut GameEvent) {
    restart(world);
}

/// The level from the start: everything that came from it goes, and comes in again.
pub fn restart(world: &mut World) {
    let spawned: Vec<Entity> =
        world.query_filtered::<Entity, With<FromLevel>>().iter(world).collect();
    for e in spawned {
        world.despawn(e); // children too
    }
    world.resource_mut::<Score>().points = 0; // a new room, a new score
    world.resource_mut::<WayMaps>().clear(); // the ground may be another
    start_room(world);
}
