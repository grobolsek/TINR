//! The game: everything specific to this game lives here, as one plugin.
//!
//! A small platformer. What is in it is data: game/data/levels and game/data/prefabs;
//! the keys are in game/data/inputs. Save a change to any of them while the game runs
//! and the level restarts with it. The rules are Rust:
//! - `characters`: how things run, jump and turn, the player and enemies alike,
//! - `combat`: hands, weapons, health, and the kinds of attacks,
//! - `ai`: how enemies decide what to do, and find their way,
//! - `level`: loading it, points, what comes back,
//! - `constants`: the numbers of all these rules, from game/data/constants.

use tinr_engine::data::settings::LoadSettings;
use tinr_engine::prelude::*;

use constants::{Constants, set_gravity};

pub mod ai;
pub mod characters;
pub mod combat;
pub mod constants;
pub mod level;

/// All of it: every folder has its own plugin.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.world.insert_resource(Assets::new(level::load::data_folder()));
        // First, so that after a reload the rest already sees the new ones.
        app.register_settings::<Constants>("constants/constants");
        app.add_systems(phase::Startup, set_gravity.after(LoadSettings));
        let mut bus = app.world.resource_mut::<EventBus>();
        bus.observe("DataReloaded", |world, _| set_gravity(world));
        app.world.insert_resource(DebugDraw { hitboxes: true, fps: true });
        app.add_plugin(characters::plugin::CharactersPlugin);
        app.add_plugin(combat::plugin::CombatPlugin);
        app.add_plugin(ai::plugin::AiPlugin);
        app.add_plugin(level::plugin::LevelPlugin);
    }
}

/// `use tinr_game::prelude::*;` brings in what main and the tests use most.
pub mod prelude {
    pub use crate::GamePlugin;
    pub use crate::ai::brain::{Brain, Mode};
    pub use crate::characters::enemy::Enemy;
    pub use crate::characters::facing::Facing;
    pub use crate::characters::player::Player;
    pub use crate::characters::runner::Runner;
    pub use crate::combat::hand::Hand;
    pub use crate::combat::health::{Health, Iframes};
    pub use crate::combat::weapon::{Weapon, held_weapon};
    pub use crate::constants::Constants;
    pub use crate::level::circle::Circle;
    pub use crate::level::load::{FromLevel, StartLevel};
    pub use crate::level::score::Score;
}
