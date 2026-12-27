//! Collider shapes (circle, box, plane) and the Body that collisions push.
//!
//! A shape is stored in the entity's local space and placed in the world from
//! its GlobalTransform when it is tested (R3: nothing world-space is stored).

use bevy_ecs::prelude::*;
use serde::Deserialize;

use crate::Vec2;
use crate::scene::transform::{GlobalTransform, Transform};

/// The shape of a collider, around the entity's position, in local space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColliderShape {
    /// A circle around the entity's position.
    Circle { radius: f32 },
    /// A box centred on the entity's position; turns with the entity.
    Rect { half_size: Vec2 },
    /// An infinite wall through the entity's position. `normal` points out of
    /// the solid side. Planes never move.
    Plane { normal: Vec2 },
}

impl ColliderShape {
    /// This shape placed in the world: moved, turned and scaled by `global`.
    pub fn place(&self, global: &GlobalTransform) -> WorldShape {
        // The entity's x axis turned by its rotation; y is x turned a quarter
        // turn, the same way GlobalTransform::child turns offsets.
        let x_axis = Vec2::from_angle(global.rot);
        match *self {
            ColliderShape::Circle { radius } => WorldShape::Circle(WorldCircle {
                center: global.pos,
                radius: radius * global.scale,
            }),
            ColliderShape::Rect { half_size } => WorldShape::Rect(WorldRect {
                center: global.pos,
                half_size: half_size * global.scale,
                axes: [x_axis, x_axis.perp()],
            }),
            ColliderShape::Plane { normal } => WorldShape::Plane(WorldPlane {
                point: global.pos,
                normal: x_axis.rotate(normal).normalize_or(Vec2::NEG_Y),
            }),
        }
    }
}

/// Something that touches other colliders. An entity without a Collider never
/// collides. Requiring Transform means a collider always has a position.
/// In data it is written flat; see ColliderData.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[require(Transform)]
#[serde(try_from = "ColliderData")]
pub struct Collider {
    pub shape: ColliderShape,
    /// What it is: "Ball", "Brick", "Wall"...
    pub layer: String,
    /// The layers it touches; "*" for all.
    pub mask: Vec<String>,
    /// A sensor reports contacts (Hit, HitEnd) but is never pushed and never pushes.
    pub sensor: bool,
}

impl Collider {
    pub fn circle(radius: f32) -> Self {
        Self::new(ColliderShape::Circle { radius })
    }

    pub fn rect(width: f32, height: f32) -> Self {
        Self::new(ColliderShape::Rect { half_size: Vec2::new(width, height) / 2.0 })
    }

    /// A wall through the entity's position; `normal` points out of the solid
    /// side, so a floor (y points down) has normal (0, -1).
    pub fn plane(normal: Vec2) -> Self {
        Self::new(ColliderShape::Plane { normal: normal.normalize_or(Vec2::NEG_Y) })
    }

    /// Half its width and height at this scale, not turned. (0, 0) for a plane.
    pub fn half_size(&self, scale: f32) -> Vec2 {
        match self.shape {
            ColliderShape::Circle { radius } => Vec2::splat(radius * scale),
            ColliderShape::Rect { half_size } => half_size * scale,
            ColliderShape::Plane { .. } => Vec2::ZERO,
        }
    }

    /// Layer "Default", touches everything, not a sensor.
    fn new(shape: ColliderShape) -> Self {
        Self { shape, layer: "Default".into(), mask: vec!["*".into()], sensor: false }
    }

    pub fn with_layer(self, layer: &str) -> Self {
        Self { layer: layer.into(), ..self }
    }

    pub fn with_mask(self, mask: &[&str]) -> Self {
        Self { mask: mask.iter().map(|m| m.to_string()).collect(), ..self }
    }

    pub fn as_sensor(self) -> Self {
        Self { sensor: true, ..self }
    }

    /// Both sides must list the other's layer (or "*") in their mask.
    pub fn touches(&self, other: &Collider) -> bool {
        let lists = |c: &Collider, layer: &str| c.mask.iter().any(|m| m == "*" || m == layer);
        lists(self, &other.layer) && lists(other, &self.layer)
    }
}

/// How a Collider is written in data: flat, so that a prefab that extends
/// another can change one field (`Collider: {size: [80, 20]}`).
///
/// ```yaml
/// Collider: {shape: circle, radius: 12, layer: Player}
/// Collider: {shape: rect, size: [24, 40], mask: [World]}
/// Collider: {shape: plane, normal: [0, -1], sensor: true}
/// ```
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ColliderData {
    shape: ShapeName,
    radius: Option<f32>,
    size: Option<Vec2>,
    normal: Option<Vec2>,
    layer: Option<String>,
    mask: Option<Vec<String>>,
    #[serde(default)]
    sensor: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum ShapeName {
    Circle,
    Rect,
    Plane,
}

/// Each shape needs its own field, and a size that can touch something.
impl TryFrom<ColliderData> for Collider {
    type Error = String;

    fn try_from(data: ColliderData) -> Result<Self, String> {
        let collider = match data.shape {
            ShapeName::Circle => {
                let radius = data.radius.ok_or("a circle needs 'radius'")?;
                if radius <= 0.0 {
                    return Err(format!("radius must be above 0, got {radius}"));
                }
                Collider::circle(radius)
            }
            ShapeName::Rect => {
                let size = data.size.ok_or("a rect needs 'size'")?;
                if size.min_element() <= 0.0 {
                    return Err(format!("size must be above 0, got [{}, {}]", size.x, size.y));
                }
                Collider::rect(size.x, size.y)
            }
            ShapeName::Plane => {
                let normal = data.normal.ok_or("a plane needs 'normal'")?;
                if normal.try_normalize().is_none() {
                    return Err("normal must not be [0, 0]".to_string());
                }
                Collider::plane(normal)
            }
        };
        Ok(Collider {
            layer: data.layer.unwrap_or(collider.layer),
            mask: data.mask.unwrap_or(collider.mask),
            sensor: data.sensor,
            shape: collider.shape,
        })
    }
}

/// Collisions push this entity out of others. A collider without a Body only
/// reports contacts. Children are never pushed: they move with their parent.
#[derive(Component, Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Body {
    /// A static body never moves (walls, planes): as if its mass were infinite.
    /// `static` in data (the word is taken in Rust).
    #[serde(rename = "static")]
    pub is_static: bool,
    pub mass: f32,
    /// How much speed is kept after a hit: 0 slides along, 1 bounces fully.
    /// Of two bodies, the bouncier one decides (a ball with 1 bounces off any wall).
    pub restitution: f32,
    /// How strongly the Gravity resource pulls it: 1 normal, 0 floats, 2 falls
    /// twice as fast. Only bodies with a Velocity fall.
    pub gravity_scale: f32,
}

/// What `Body: {}` is in data: a body that moves, with mass 1.
impl Default for Body {
    fn default() -> Self {
        Self::dynamic(1.0)
    }
}

impl Body {
    /// A body that moves, with this mass.
    pub fn dynamic(mass: f32) -> Self {
        Self { is_static: false, mass, restitution: 0.0, gravity_scale: 1.0 }
    }

    /// A body that never moves.
    pub fn fixed() -> Self {
        Self { is_static: true, mass: 0.0, restitution: 0.0, gravity_scale: 0.0 }
    }

    pub fn with_restitution(self, restitution: f32) -> Self {
        Self { restitution, ..self }
    }

    pub fn with_gravity_scale(self, gravity_scale: f32) -> Self {
        Self { gravity_scale, ..self }
    }

    /// 1 / mass, or 0 for a static body: what the push and bounce maths use.
    pub fn inverse_mass(&self) -> f32 {
        if self.is_static || self.mass <= 0.0 { 0.0 } else { 1.0 / self.mass }
    }
}

/// A circle placed in the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldCircle {
    pub center: Vec2,
    pub radius: f32,
}

/// A box placed in the world. `axes` are its two edge directions (unit length,
/// turned with the entity); its half-size runs along them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldRect {
    pub center: Vec2,
    pub half_size: Vec2,
    pub axes: [Vec2; 2],
}

impl WorldRect {
    /// Going round the box: (-x, -y), (+x, -y), (+x, +y), (-x, +y) in its own axes.
    pub fn corners(&self) -> [Vec2; 4] {
        let [ax, ay] = self.axes;
        let (x, y) = (ax * self.half_size.x, ay * self.half_size.y);
        let c = self.center;
        [c - x - y, c + x - y, c + x + y, c - x + y]
    }
}

/// A plane placed in the world: a point on it and its (unit) normal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldPlane {
    pub point: Vec2,
    pub normal: Vec2,
}

/// A collider shape in world space, ready to be tested.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WorldShape {
    Circle(WorldCircle),
    Rect(WorldRect),
    Plane(WorldPlane),
}
