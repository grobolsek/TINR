//! The TINR engine: everything that is not a game.

/// The engine's name, used by the game's window title.
pub const NAME: &str = "FRI the ninja";

pub mod app;
pub mod determinism;
pub mod events;
pub mod input;
pub mod lifetime;
pub mod log;
pub mod relations;
pub mod render;
pub mod state;
pub mod time;
pub mod transform;
pub mod value;

/// Every engine plugin, in the order they should be added.
pub struct DefaultPlugins;

impl app::Plugin for DefaultPlugins {
    fn build(&self, app: &mut app::App) {
        app.add_plugin(transform::TransformPlugin);
        app.add_plugin(lifetime::LifetimePlugin);
        app.add_plugin(relations::RelationsPlugin);
    }
}

/// `use tinr_engine::prelude::*;` brings in what game code uses most.
pub mod prelude {
    pub use crate::app::{App, Plugin, phase};
    pub use crate::determinism::{Rng, Seq};
    pub use crate::events::{EventBus, FireExt, GameEvent, fire};
    pub use crate::input::RawInput;
    pub use crate::lifetime::Lifetime;
    pub use crate::log::{Log, label};
    pub use crate::relations::{Instigated, Instigator, OwnedBy, Owns};
    pub use crate::render::{Shape, Sprite};
    pub use crate::state::{AppState, OnEnter, OnExit, in_state};
    pub use crate::time::Time;
    pub use crate::transform::{GlobalTransform, Spin, Transform, Velocity};
    pub use crate::value::Value;
    pub use crate::{DefaultPlugins, Vec2};
    pub use bevy_ecs::prelude::*;
}

// Re-exported so the other crates use exactly the engine's versions.
pub use bevy_ecs;
pub use glam::Vec2;

#[cfg(test)]
mod tests {
    #[test]
    fn name_is_set() {
        assert_eq!(super::NAME, "TINR");
    }
}
