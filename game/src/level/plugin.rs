//! LevelPlugin: the level from its file, points, new enemies, the draggable circle.

use tinr_engine::prelude::*;

use super::circle::{Circle, drag};
use super::load::{StartLevel, restart_room, start_room};
use super::respawn::{Respawns, spawn_next};
use super::score::{Score, count_kill, show_score};

pub struct LevelPlugin;

impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.register_component::<Circle>("Circle");
        app.register_component::<Respawns>("Respawns");
        app.world.init_resource::<Score>();
        app.world.init_resource::<StartLevel>();
        app.add_systems(phase::Startup, start_room);
        app.add_systems(phase::Update, show_score);
        app.add_systems(phase::Decide, drag);

        let mut bus = app.world.resource_mut::<EventBus>();
        bus.observe("DataReloaded", restart_room);
        bus.observe("Killed", count_kill);
        bus.observe("Killed", spawn_next);
    }
}
