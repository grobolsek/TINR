//! Where things are and how they move. A Transform is relative to the entity's
//! ChildOf parent; GlobalTransform is where it ends up in the world.

use bevy_ecs::prelude::*;
use serde::Deserialize;

use crate::Vec2;
use crate::runtime::app::{App, Plugin, phase};
use crate::runtime::determinism::Seq;
use crate::runtime::time::Time;

/// Position, rotation and size, relative to the ChildOf parent if there is one.
/// Every Transform automatically gets a GlobalTransform, a PrevGlobal and a Seq
/// (its place in the stable order).
#[derive(Component, Debug, Clone, Copy, PartialEq, Deserialize)]
#[require(GlobalTransform, PrevGlobal, Seq)]
#[serde(default, deny_unknown_fields)]
pub struct Transform {
    pub pos: Vec2,
    /// Radians; positive turns clockwise on screen, because y points down.
    pub rot: f32,
    /// 1 is normal size.
    pub scale: f32,
}

impl Default for Transform {
    fn default() -> Self {
        Self { pos: Vec2::ZERO, rot: 0.0, scale: 1.0 }
    }
}

impl Transform {
    pub fn at(x: f32, y: f32) -> Self {
        Self::from_pos(Vec2::new(x, y))
    }

    pub fn from_pos(pos: Vec2) -> Self {
        Self { pos, ..Default::default() }
    }

    pub fn with_rot(self, rot: f32) -> Self {
        Self { rot, ..self }
    }

    pub fn with_scale(self, scale: f32) -> Self {
        Self { scale, ..self }
    }
}

/// Where the entity really is: its Transform placed inside all of its parents'.
/// Derived data (R3): `propagate` rebuilds it, gameplay code never writes it.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct GlobalTransform {
    pub pos: Vec2,
    pub rot: f32,
    pub scale: f32,
}

impl Default for GlobalTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl GlobalTransform {
    /// The world itself: the "parent" of every root.
    pub const IDENTITY: Self = Self { pos: Vec2::ZERO, rot: 0.0, scale: 1.0 };

    /// A child's global transform: its local transform placed inside this one.
    /// The offset turns with the parent and grows with its scale.
    pub fn child(&self, local: &Transform) -> Self {
        Self {
            pos: self.pos + Vec2::from_angle(self.rot).rotate(local.pos) * self.scale,
            rot: self.rot + local.rot,
            scale: self.scale * local.scale,
        }
    }

    /// Between `self` (alpha 0) and `to` (alpha 1): what the renderer draws.
    pub fn lerp(&self, to: &Self, alpha: f32) -> Self {
        Self {
            pos: self.pos.lerp(to.pos, alpha),
            rot: self.rot + (to.rot - self.rot) * alpha,
            scale: self.scale + (to.scale - self.scale) * alpha,
        }
    }
}

/// The GlobalTransform at the start of the current tick; the renderer draws
/// between this and GlobalTransform. None until the first tick.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct PrevGlobal(pub Option<GlobalTransform>);

/// Units per second.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Velocity {
    pub v: Vec2,
}

impl Velocity {
    pub fn new(x: f32, y: f32) -> Self {
        Self { v: Vec2::new(x, y) }
    }
}

/// Radians per second.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Spin {
    pub speed: f32,
}

/// System: move and turn everything that has a Velocity or a Spin by one tick.
pub fn integrate(
    time: Res<Time>,
    mut movers: Query<(&mut Transform, Option<&Velocity>, Option<&Spin>)>,
) {
    let dt = time.dt as f32;
    for (mut t, vel, spin) in &mut movers {
        if let Some(vel) = vel {
            t.pos += vel.v * dt;
        }
        if let Some(spin) = spin {
            t.rot += spin.speed * dt;
        }
    }
}

/// System (Decide, first): remember where everything is before it moves.
pub fn store_previous(mut q: Query<(&GlobalTransform, &mut PrevGlobal)>) {
    for (global, mut prev) in &mut q {
        prev.0 = Some(*global);
    }
}

/// System: rebuild every GlobalTransform from the Transforms and the ChildOf
/// hierarchy, each parent before its children. A child whose parent has no
/// Transform is not placed.
pub fn propagate(
    roots: Query<Entity, (With<Transform>, Without<ChildOf>)>,
    locals: Query<(&Transform, Option<&Children>)>,
    mut globals: Query<&mut GlobalTransform>,
) {
    let mut stack = Vec::new();
    for root in &roots {
        stack.push((root, GlobalTransform::IDENTITY));
        while let Some((e, parent)) = stack.pop() {
            let Ok((local, children)) = locals.get(e) else { continue };
            let global = parent.child(local);
            if let Ok(mut g) = globals.get_mut(e) {
                *g = global;
            }
            if let Some(children) = children {
                stack.extend(children.iter().map(|child| (child, global)));
            }
        }
    }
}

/// Whether anything got a Transform since the last frame.
fn something_new(new: Query<(), Added<Transform>>) -> bool {
    !new.is_empty()
}

/// Stores previous positions (Decide), moves things (Simulate) and keeps the
/// global transforms current: after moving, at the end of every tick, and once
/// per frame for anything spawned outside a tick. A level loaded between two
/// ticks is also placed before the next one: its first previous position would
/// otherwise be (0, 0), and everything would be drawn (and the camera start) there.
pub struct TransformPlugin;

impl Plugin for TransformPlugin {
    fn build(&self, app: &mut App) {
        app.register_component::<Transform>("Transform");
        app.register_component::<Velocity>("Velocity");
        app.register_component::<Spin>("Spin");
        app.add_systems(phase::First, propagate.run_if(something_new));
        app.add_systems(phase::Decide, store_previous);
        app.add_systems(phase::Simulate, (integrate, propagate).chain());
        app.add_systems(phase::SyncPhase, propagate);
        app.add_systems(phase::Update, propagate);
    }
}
