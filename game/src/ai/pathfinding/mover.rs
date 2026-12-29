//! Whether a move works out: a small simulation of one body among boxes, with the same
//! steps as a tick of the game.

use tinr_engine::physics::collision::broad_phase::Aabb;
use tinr_engine::physics::collision::sat::SLOP;
use tinr_engine::prelude::*;

use crate::characters::runner::move_towards;
use crate::{GRAVITY, MAX_FALL};

/// A move that takes longer than this is none, in seconds.
const LONGEST_MOVE: f32 = 2.5;

/// What decides where someone can get to. Whoever has the same shares a WayMap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mover {
    pub half: Vec2,
    pub run_speed: f32,
    pub ground_accel: f32,
    pub air_accel: f32,
    pub jump_speed: f32,
    /// The length of a tick, in seconds: the simulation has to take the same steps as
    /// the game, and how long those are is up to the platform's Config.
    pub dt: f32,
}

impl Mover {
    pub(super) fn highest_jump(&self) -> f32 {
        self.jump_speed * self.jump_speed / (2.0 * GRAVITY)
    }

    /// Imagines the move from one spot to another: starts standing, maybe jumps, and
    /// keeps going towards `to`, like `follow_ways` does it. Every round is a tick of
    /// the game: move_runner, gravity, moving, being pushed out of what is solid. The
    /// number of ticks it takes, or None if it does not end there.
    pub(super) fn try_move(&self, near: &[Aabb], from: Vec2, to: Vec2, jump: bool) -> Option<u32> {
        let dt = self.dt;
        let (mut at, mut v, mut on_ground) = (from, Vec2::ZERO, true);
        for tick in 0..(LONGEST_MOVE / dt).round() as u32 {
            let accel = if on_ground { self.ground_accel } else { self.air_accel };
            v.x = move_towards(v.x, steer(to.x - at.x, self.half.x) * self.run_speed, accel * dt);
            if jump && tick == 0 {
                v.y = -self.jump_speed;
            }
            v.y = (v.y + GRAVITY * dt).min(MAX_FALL);
            at += v * dt;

            on_ground = false;
            let moved_to = at; // everything it touches there counts, then it is pushed
            for b in near {
                let Some((out, depth)) = touch(b, moved_to, self.half) else { continue };
                at += out * depth.max(0.0);
                v -= out * v.dot(out).min(0.0); // only the speed into the box is lost
                on_ground |= out.y < 0.0;
            }
            // Not on the way up: a jump that brushes a corner goes on.
            if on_ground && v.y >= 0.0 && (at.x - to.x).abs() < 3.0 && (at.y - to.y).abs() < 2.0 {
                return Some(tick + 1);
            }
            if at.y > from.y.max(to.y) + 8.0 {
                return None; // it has fallen past both
            }
        }
        None
    }
}

/// Full speed towards something, slower when it is nearly there.
pub(super) fn steer(far: f32, slow_from: f32) -> f32 {
    (far / slow_from).clamp(-1.0, 1.0)
}

/// Whether a body with its middle at `at` is in the box.
pub(super) fn overlap(b: &Aabb, at: Vec2, half: Vec2) -> bool {
    (at + half).cmpgt(b.min).all() && (at - half).cmplt(b.max).all()
}

/// How a body with its middle at `at` touches a box, as the collisions of the game see
/// it: the shortest direction out of the box, and how deep it is in it. None if it does
/// not touch it.
fn touch(b: &Aabb, at: Vec2, half: Vec2) -> Option<(Vec2, f32)> {
    if !overlap(b, at, half + SLOP) {
        return None; // nearly always
    }
    let ways_out = [
        (Vec2::NEG_X, at.x + half.x - b.min.x),
        (Vec2::X, b.max.x - at.x + half.x),
        (Vec2::NEG_Y, at.y + half.y - b.min.y),
        (Vec2::Y, b.max.y - at.y + half.y),
    ];
    ways_out.into_iter().min_by(|a, b| a.1.total_cmp(&b.1))
}
