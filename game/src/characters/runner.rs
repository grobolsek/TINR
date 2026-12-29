//! Running and jumping.

use serde::Deserialize;
use tinr_engine::prelude::*;

/// How something runs and jumps, following its Intent: the player, walking
/// enemies. Every setting comes from data; none has a default, so leaving one
/// out is reported.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Runner {
    /// Top running speed, in pixels per second.
    pub run_speed: f32,
    /// How fast it is reached (or lost), on the ground and in the air.
    pub ground_accel: f32,
    pub air_accel: f32,
    /// Upward speed at the start of a jump. The highest jump is about
    /// jump_speed² / (2 · GRAVITY) = 136 px (a few less with fixed ticks).
    pub jump_speed: f32,
    /// A jump asked for this long before landing still happens, in seconds.
    pub jump_buffer: f32,
    /// Extra pull down while fast_falling in the air, in pixels per second².
    pub fast_fall: f32,
    /// Number of jumps in mid-air allowed.
    pub air_jumps: i32,
    /// Number of air jumps left.
    #[serde(skip)]
    pub air_jumps_left: i32,
    /// Counts down a jump that was asked for but could not happen yet. Set by
    /// input (the player) or AI; state, not a setting, so it is not in data.
    #[serde(skip)]
    pub jump_buffer_left: f32,
    /// Pull down harder this tick, if in the air. Set by input (the player) or
    /// AI; state, so it is not in data.
    #[serde(skip)]
    pub fast_falling: bool,
}

/// System (Decide): run towards the speed the Intent asks for, jump if a jump is
/// waiting and it stands on something or has a jump in the air left, fall faster while
/// fast_falling.
pub fn move_runner(
    time: Res<Time>,
    mut runners: Query<(&mut Runner, &Intent, &mut Velocity, &Grounded)>,
) {
    let dt = time.dt as f32;
    for (mut runner, intent, mut vel, grounded) in &mut runners {
        let accel = if grounded.on_ground { runner.ground_accel } else { runner.air_accel };
        vel.v.x = move_towards(vel.v.x, intent.dir.x * runner.run_speed, accel * dt);

        if grounded.on_ground {
            runner.air_jumps_left = runner.air_jumps;
        }
        if runner.jump_buffer_left > 0.0 && (grounded.on_ground || runner.air_jumps_left > 0) {
            vel.v.y = -runner.jump_speed;
            runner.jump_buffer_left = 0.0;
            if !grounded.on_ground {
                runner.air_jumps_left -= 1;
            }
        } else {
            runner.jump_buffer_left = (runner.jump_buffer_left - dt).max(0.0);
        }

        if !grounded.on_ground && runner.fast_falling {
            vel.v.y += runner.fast_fall * dt;
        }
    }
}

/// `from` moved towards `to` by at most `step`.
pub fn move_towards(from: f32, to: f32, step: f32) -> f32 {
    if (to - from).abs() <= step { to } else { from + step * (to - from).signum() }
}
