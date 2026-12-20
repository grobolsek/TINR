//! Debug drawing switches. Only data: the platform crate draws the overlays.

use bevy_ecs::prelude::*;

/// What extra the platform draws on top of the game. The toggle_hitboxes action (input.yaml) toggles `hitboxes`.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DebugDraw {
    /// Collider outlines: green for bodies, cyan for colliders without a Body,
    /// yellow for sensors.
    pub hitboxes: bool,
}
