//! The TINR engine: everything that is not a game.

/// The engine's name, used by the game's window title.
pub const NAME: &str = "FRI the ninja";

pub mod data;
pub mod events;
pub mod graphics;
pub mod input;
pub mod physics;
pub mod runtime;
pub mod scene;

/// Every engine plugin, in the order they should be added.
pub struct DefaultPlugins;

impl runtime::app::Plugin for DefaultPlugins {
    fn build(&self, app: &mut runtime::app::App) {
        app.add_plugin(scene::transform::TransformPlugin);
        app.add_plugin(scene::lifetime::LifetimePlugin);
        app.add_plugin(scene::relations::RelationsPlugin);
        app.add_plugin(physics::plugin::PhysicsPlugin);
    }
}

/// `use tinr_engine::prelude::*;` brings in what game code uses most.
pub mod prelude {
    pub use crate::data::value::Value;
    pub use crate::events::bus::{EventBus, FireExt, GameEvent, fire};
    pub use crate::graphics::debug::DebugDraw;
    pub use crate::graphics::sprite::{Shape, Sprite};
    pub use crate::input::raw::RawInput;
    pub use crate::physics::collision::collider::{Body, Collider};
    pub use crate::physics::collision::grounded::Grounded;
    pub use crate::physics::movement::Gravity;
    pub use crate::runtime::app::{App, Plugin, phase};
    pub use crate::runtime::determinism::{Rng, Seq};
    pub use crate::runtime::log::{Log, label};
    pub use crate::runtime::state::{AppState, OnEnter, OnExit, in_state};
    pub use crate::runtime::time::Time;
    pub use crate::scene::lifetime::Lifetime;
    pub use crate::scene::relations::{Instigated, Instigator, OwnedBy, Owns};
    pub use crate::scene::transform::{GlobalTransform, Spin, Transform, Velocity};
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
