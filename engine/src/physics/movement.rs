//! Movement forces: gravity and the speed limit on falling.

use bevy_ecs::prelude::*;

use super::collision::collider::Body;
use crate::Vec2;
use crate::runtime::time::Time;
use crate::scene::transform::Velocity;

/// The pull on every Body with a Velocity, in units per second². Off (zero)
/// unless the game inserts one, so a top-down game never falls:
/// `app.world.insert_resource(Gravity::down(1800.0).with_max_fall(900.0))`.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Gravity {
    pub accel: Vec2,
    /// The fastest anything falls (along `accel`), in units per second. Also
    /// keeps a long fall from tunnelling through a thin floor.
    pub max_fall: f32,
}

impl Default for Gravity {
    fn default() -> Self {
        Self { accel: Vec2::ZERO, max_fall: f32::INFINITY }
    }
}

impl Gravity {
    /// Pulling down the screen (y points down).
    pub fn down(strength: f32) -> Self {
        Self { accel: Vec2::new(0.0, strength), ..Default::default() }
    }

    pub fn with_max_fall(self, max_fall: f32) -> Self {
        Self { max_fall, ..self }
    }

    /// The direction things fall, or straight down when there is no gravity.
    pub fn down_dir(&self) -> Vec2 {
        self.accel.try_normalize().unwrap_or(Vec2::Y)
    }
}

/// System (Simulate, before integrate): speed every falling body up by gravity,
/// then cap its falling speed. Only the part of the velocity along gravity is
/// capped, so running sideways while falling is untouched.
pub fn apply_gravity(
    time: Res<Time>,
    gravity: Res<Gravity>,
    mut bodies: Query<(&Body, &mut Velocity)>,
) {
    if gravity.accel == Vec2::ZERO {
        return;
    }
    let dt = time.dt as f32;
    let down = gravity.down_dir();
    for (body, mut vel) in &mut bodies {
        if body.is_static || body.gravity_scale == 0.0 {
            continue;
        }
        vel.v += gravity.accel * body.gravity_scale * dt;
        let falling = vel.v.dot(down);
        if falling > gravity.max_fall {
            vel.v -= down * (falling - gravity.max_fall);
        }
    }
}
