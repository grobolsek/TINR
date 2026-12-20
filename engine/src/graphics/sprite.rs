//! What things look like. Only data: the platform crate does the drawing.

use bevy_ecs::prelude::*;
use serde::Deserialize;

use crate::Vec2;
use crate::graphics::atlas::Atlases;
use crate::graphics::hud::Hud;
use crate::runtime::app::{App, Plugin};

/// Written in data as `circle` or `rect`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    #[default]
    Rect,
    Circle,
}

#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sprite {
    pub shape: Shape,
    pub size: Vec2,
    pub radius: f32,
    /// Red, green, blue, 0-255.
    pub color: [u8; 3],
    /// Higher layers are drawn on top.
    pub layer: i32,
    /// The atlas (atlases/<name>.yaml) the picture is in. With `region`, the
    /// picture is drawn instead of the shape, `size` large.
    pub atlas: Option<String>,
    /// The picture's name in the atlas.
    pub region: Option<String>,
    /// Drawn mirrored left to right (facing left).
    pub flip_x: bool,
    /// Where it is drawn relative to the entity, in pixels at scale 1. Turns
    /// and scales with the entity; x is mirrored with `flip_x`. Colliders do not move.
    pub offset: Vec2,
}

impl Default for Sprite {
    fn default() -> Self {
        Self {
            shape: Shape::Rect,
            size: Vec2::new(32.0, 32.0),
            radius: 16.0,
            color: [255, 0, 0],
            layer: 0,
            atlas: None,
            region: None,
            flip_x: false,
            offset: Vec2::ZERO,
        }
    }
}

impl Sprite {
    pub fn rect(w: f32, h: f32, color: [u8; 3]) -> Self {
        Self { shape: Shape::Rect, size: Vec2::new(w, h), color, ..Default::default() }
    }

    pub fn circle(radius: f32, color: [u8; 3]) -> Self {
        Self { shape: Shape::Circle, radius, color, ..Default::default() }
    }
}

/// Lets data files name Sprite. The drawing itself is in the platform crate.
pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, app: &mut App) {
        app.register_component::<Sprite>("Sprite");
        app.world.init_resource::<Atlases>();
        app.world.init_resource::<Hud>();
    }
}
