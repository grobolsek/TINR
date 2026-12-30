//! LevelPlugin: the level from its file, points, hearts, new enemies, the draggable circle,
//! pausing and restarting.

use tinr_engine::prelude::*;
use tinr_engine::scene::transform::propagate;

use super::circle::{Circle, drag};
use super::controls::{pause, restart_on_key};
use super::hearts::show_hearts;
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
        app.add_systems(
            phase::Update,
            (pause, restart_on_key.before(propagate), show_score, show_hearts).chain(),
        );
        app.add_systems(phase::Decide, drag);

        let mut bus = app.world.resource_mut::<EventBus>();
        bus.observe("DataReloaded", restart_room);
        bus.observe("Killed", count_kill);
        bus.observe("Killed", spawn_next);
    }
}
