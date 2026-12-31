//! Dashing: a short, fast move the way a character faces.

use serde::Deserialize;
use tinr_engine::prelude::*;

use super::facing::Facing;
use super::runner::Runner;
use crate::combat::health::Iframes;

/// Can dash. Needs a Runner and Facing too; with Iframes, nothing hurts it meanwhile. Every setting comes from data; none has a
/// default, so leaving one out is reported.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dash {
    /// How long a dash takes, in seconds (rounded to whole ticks).
    pub dash_time: f32,
    /// How far it gets in that time, in pixels.
    pub dash_range: f32,
    /// From the start of a dash until the next one can start, in seconds.
    pub dash_cooldown: f32,
    /// A dash was asked for, and move_dash has not looked at it yet. Set by input
    /// (the player); state, so it is not in data.
    #[serde(skip)]
    pub asked: bool,
    /// Seconds until it can dash again.
    #[serde(skip)]
    pub dash_cooldown_left: f32,
    /// None: not dashing. Some(0): the last tick of the dash is over, and it still has
    /// to be slowed down.
    #[serde(skip)]
    pub ticks_left: Option<u32>,
    /// Of the dash that is going on: pixels per second, and -1 (left) or 1 (right).
    #[serde(skip)]
    pub speed: f32,
    #[serde(skip)]
    pub dir: f32,
}

/// Handler for "Input.dash": only remember that a dash was asked for. Whether it
/// happens is up to move_dash.
pub fn buffer_dash(world: &mut World, ev: &mut GameEvent) {
    if let Some(mut dash) = ev.target.and_then(|e| world.get_mut::<Dash>(e)) {
        dash.asked = true;
    }
}

/// System (Decide, after move_runner, which would slow the dash down): start a dash
/// that was asked for if the cooldown is over, and keep up its speed until it ends.
/// Whoever has Iframes is safe for as long as it dashes.
pub fn move_dash(
    time: Res<Time>,
    mut dashers: Query<(&mut Dash, &Runner, &Facing, &mut Velocity, Option<&mut Iframes>)>,
) {
    let dt = time.dt as f32;
    for (mut dasher, runner, facing, mut vel, iframes) in &mut dashers {
        dasher.dash_cooldown_left = (dasher.dash_cooldown_left - dt).max(0.0);

        if dasher.asked && dasher.ticks_left.is_none() && dasher.dash_cooldown_left == 0.0 {
            // Whole ticks, and the speed that covers the range in exactly that many.
            let ticks = (dasher.dash_time / dt).round().max(1.0);
            // Safe until the dash ends. One tick more, because count_down_iframes takes one
            // off before this tick's hits. max: being safe for longer already stays so.
            if let Some(mut iframes) = iframes {
                iframes.left = iframes.left.max((ticks + 1.0) * dt);
            }
            dasher.ticks_left = Some(ticks as u32);
            dasher.speed = dasher.dash_range / (ticks * dt);
            dasher.dir = facing.dir.signum(); // turning halfway does not bend it
            dasher.dash_cooldown_left = dasher.dash_cooldown;
        }
        dasher.asked = false; // also when it could not start: too early is forgotten

        match dasher.ticks_left {
            // One tick after the last one: that one's speed was still needed to move.
            Some(0) => {
                vel.v.x = vel.v.x.clamp(-runner.run_speed, runner.run_speed);
                dasher.ticks_left = None;
            }
            Some(ticks) => {
                vel.v.x = dasher.dir * dasher.speed;
                vel.v.y = vel.v.y.min(0.0); // does not fall, but a jump still goes up
                dasher.ticks_left = Some(ticks - 1);
            }
            None => {}
        }
    }
}
