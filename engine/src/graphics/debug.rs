//! Debug drawing switches. Only data: the platform crate draws the overlays.

use bevy_ecs::prelude::*;

use crate::Vec2;

/// What extra the platform draws on top of the game. The actions toggle_hitboxes and
/// toggle_fps (settings/inputs/dev.yaml) turn them on and off, the UserSettings say how it
/// starts.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DebugDraw {
    /// Collider outlines: green for bodies, cyan for colliders without a Body,
    /// yellow for sensors.
    pub hitboxes: bool,
    /// How many frames a second are drawn, at the top in the middle.
    pub fps: bool,
}

/// Lines the game wants to show over the picture, in world coordinates: the way an
/// enemy has planned, say. They are drawn together with the hitboxes. The game
/// writes them anew every frame.
#[derive(Resource, Debug, Default, Clone)]
pub struct DebugLines(pub Vec<DebugLine>);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DebugLine {
    pub from: Vec2,
    pub to: Vec2,
    /// Red, green, blue, 0-255.
    pub color: [u8; 3],
}
