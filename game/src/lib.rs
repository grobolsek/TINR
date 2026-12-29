//! The game: everything specific to this game lives here, as one plugin.
//!
//! A small platformer. What is in it is data: game/data/levels and game/data/prefabs;
//! the keys are in game/data/input.yaml. Save a change to any of them while the game
//! runs and the level restarts with it. The rules are Rust:
//! - `characters`: how things run, jump and turn, the player and enemies alike,
//! - `combat`: hands, weapons, health, and the kinds of attacks,
//! - `ai`: how enemies decide what to do, and find their way,
//! - `level`: loading it, points, what comes back.

use tinr_engine::prelude::*;

pub mod ai;
pub mod characters;
pub mod combat;
pub mod level;

/// Pull down, in pixels per second².
pub const GRAVITY: f32 = 1800.0;
/// The fastest anything falls, in pixels per second.
pub const MAX_FALL: f32 = 900.0;

/// All of it: every folder has its own plugin.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.world.insert_resource(Assets::new(level::load::data_folder()));
        app.world.insert_resource(Gravity::down(GRAVITY).with_max_fall(MAX_FALL));
        app.world.insert_resource(DebugDraw { hitboxes: true });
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
    pub use crate::combat::health::Health;
    pub use crate::combat::weapon::{Weapon, held_weapon};
    pub use crate::level::circle::Circle;
    pub use crate::level::load::{FromLevel, StartLevel};
    pub use crate::level::score::Score;
}
