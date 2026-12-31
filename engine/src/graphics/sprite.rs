//! What things look like. Only data: the platform crate does the drawing.

use bevy_ecs::prelude::*;
use serde::Deserialize;

use crate::Vec2;
use crate::graphics::atlas::Atlases;
use crate::graphics::debug::{DebugDraw, DebugLines};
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
    /// Fills `size` by repeating the picture instead of stretching it, for
    /// ground of any size: its borders [left, top, right, bottom], in picture
    /// pixels, stay at the edges and what is between them repeats. `size` is
    /// then in picture pixels too; Transform.scale makes them bigger.
    pub slice: Option<[u32; 4]>,
    /// Where it is drawn relative to the entity, in pixels at scale 1. Turns
    /// and scales with the entity; x is mirrored with `flip_x`. Colliders do not move.
    pub offset: Vec2,
    /// Turns only the picture, in degrees, for one that is not drawn the way the
    /// entity points. Mirrored with `flip_x`.
    pub angle: f32,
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
            slice: None,
            offset: Vec2::ZERO,
            angle: 0.0,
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

/// A piece of a sliced picture along one axis: `len` pixels of it, from pixel
/// `from`, drawn `at` pixels from the start of the sprite.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub from: f32,
    pub len: f32,
    pub at: f32,
}

/// One axis of a sliced picture that is `picture` pixels long, filling `size`:
/// its first border, its middle as often as it fits (the last one cut short),
/// its last border. In a size smaller than the borders the first one wins.
pub fn slice_axis(picture: f32, first: f32, last: f32, size: f32) -> Vec<Piece> {
    let middle = (picture - first - last).max(1.0);
    let start = first.min(size);
    let end = last.min(size - start);
    let mut pieces = vec![Piece { from: 0.0, len: start, at: 0.0 }];
    let mut at = start;
    while at < size - end {
        let len = middle.min(size - end - at);
        pieces.push(Piece { from: first, len, at });
        at += len;
    }
    pieces.push(Piece { from: picture - end, len: end, at: size - end });
    pieces.retain(|p| p.len > 0.0);
    pieces
}

/// Lets data files name Sprite. The drawing itself is in the platform crate.
pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, app: &mut App) {
        app.register_component::<Sprite>("Sprite");
        app.world.init_resource::<Atlases>();
        app.world.init_resource::<Hud>();
        app.world.init_resource::<DebugDraw>();
        app.world.init_resource::<DebugLines>();
    }
}
