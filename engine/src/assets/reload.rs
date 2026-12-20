//! Hot reload: change a data file while the game runs, and the change is in.
//! Every half second the files that were read are checked on disk; if one
//! changed, all data is compiled again. Mistakes are logged and the game keeps
//! the data it had; otherwise a "DataReloaded" event tells the game.

use bevy_ecs::prelude::*;

use crate::assets::server::Assets;
use crate::events::bus::{GameEvent, fire};
use crate::graphics::atlas::Atlases;
use crate::runtime::app::{App, Plugin, phase};
use crate::runtime::log::Log;
use crate::runtime::time::Time;
use crate::scene::level::check_all;
use crate::scene::prefab::Prefabs;

/// Reloads the data if a file changed. Returns the changed files, or None.
pub fn reload_changed(world: &mut World) -> Option<Vec<String>> {
    let changed = world.resource_mut::<Assets>().take_changed();
    if changed.is_empty() {
        return None;
    }
    // Keep what works now, in case the new files have mistakes.
    let old_files = world.resource_mut::<Assets>().take_parsed();
    let old_prefabs = std::mem::take(&mut world.resource_mut::<Prefabs>().compiled);
    let old_atlases = std::mem::take(&mut world.resource_mut::<Atlases>().compiled);

    let (_, errors) = check_all(world);
    if errors.is_empty() {
        let text = format!("reloaded {}", changed.join(", "));
        world.resource_mut::<Log>().info(text);
        fire(world, GameEvent::new("DataReloaded").with("files", changed.len() as i32));
    } else {
        let mut log = world.resource_mut::<Log>();
        for e in errors {
            log.error(e.to_string());
        }
        log.warn("reload failed: the game keeps the data it had");
        world.resource_mut::<Assets>().restore_parsed(old_files);
        world.resource_mut::<Prefabs>().compiled = old_prefabs;
        world.resource_mut::<Atlases>().compiled = old_atlases;
    }
    Some(changed)
}

/// System (Last, every frame): looks at the files every half second of real time.
fn watch_files(world: &mut World, mut waited: Local<f64>) {
    *waited += world.resource::<Time>().real_dt;
    if *waited >= 0.5 {
        *waited = 0.0;
        reload_changed(world);
    }
}

pub struct HotReloadPlugin;

impl Plugin for HotReloadPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(phase::Last, watch_files);
    }
}
