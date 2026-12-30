//! Following a way through the graph.

use serde::Deserialize;
use tinr_engine::bevy_ecs::query::QueryData;
use tinr_engine::graphics::debug::{DebugLine, DebugLines};
use tinr_engine::prelude::*;

use super::mover::{Mover, steer};
use super::way_map::{Step, WayMaps, boxes};
use crate::characters::runner::Runner;
use crate::constants::Constants;

/// Gets to its goal by the quickest way over the whole level, instead of straight
/// at it. Where it wants to go is up to its Brain.
#[derive(Component, Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pathfinder {
    /// A way that takes longer than this many seconds is not worth it: it stays where
    /// it is instead.
    pub longest_way: f32,
    /// Where its middle should get to; None: it stays where it is. State.
    #[serde(skip)]
    pub goal: Option<Vec2>,
    /// How far to the side of the goal it stops, if there is room: whoever stands there
    /// is not to be jumped on. State.
    #[serde(skip)]
    pub keep_off: f32,
    /// What is left of its way, the next step first. State.
    #[serde(skip)]
    pub way: Vec<Step>,
    /// Seconds until it looks for a new way. State.
    #[serde(skip)]
    pub plan_in: f32,
}

/// What it takes to follow a way: what it asks for, and what it can do.
#[derive(QueryData)]
#[query_data(mutable)]
pub struct Follower {
    finder: &'static mut Pathfinder,
    intent: &'static mut Intent,
    runner: &'static mut Runner,
    vel: &'static Velocity,
    grounded: &'static Grounded,
    collider: &'static Collider,
    at: &'static GlobalTransform,
}

/// System (Decide, after think): everyone with a Pathfinder and a goal takes the
/// next step on the way there.
pub fn follow_ways(
    time: Res<Time>,
    constants: Res<Constants>,
    solids: Query<(&Collider, &Body, &GlobalTransform)>,
    mut maps: ResMut<WayMaps>,
    mut followers: Query<Follower>,
) {
    let numbers = constants.pathfinding;
    for follower in &mut followers {
        let FollowerItem { mut finder, mut intent, mut runner, vel, grounded, collider, at } =
            follower;
        let half = collider.half_size(at.scale);
        let mover = Mover {
            half,
            run_speed: runner.run_speed,
            ground_accel: runner.ground_accel,
            air_accel: runner.air_accel,
            jump_speed: runner.jump_speed,
            dt: time.fixed_dt as f32,
            air_jumps: runner.air_jumps,
            constants: *constants,
        };
        // Also without a goal, so that the graph is there before the first chase.
        let map = maps.for_mover(mover, || boxes(solids.iter()));

        finder.plan_in -= time.dt as f32;
        let Some(goal) = finder.goal else {
            finder.way.clear();
            finder.plan_in = 0.0; // the next goal is planned for at once
            continue;
        };
        intent.dir.x = 0.0; // stands, unless there is a step to take
        if grounded.on_ground && finder.plan_in <= 0.0 {
            finder.way = map.way(at.pos, goal, finder.keep_off, finder.longest_way);
            finder.plan_in = numbers.plan_every;
        }
        // The next step that is not done yet.
        let is_done = |step: &Step| {
            grounded.on_ground
                && (step.to.x - at.pos.x).abs() < numbers.arrived
                && (step.to.y - at.pos.y).abs() < numbers.same_height
        };
        if finder.way.first().is_some_and(is_done) {
            finder.way.remove(0);
        }
        let Some(step) = finder.way.first_mut() else { continue }; // it is there

        let to_start = step.from.x - at.pos.x;

        if step.jump > 0 && !grounded.on_ground {
            intent.dir.x = steer(step.to.x - at.pos.x, half.x);
            if vel.v.y >= 0.0 {
                runner.jump_buffer_left = runner.jump_buffer;
                step.jump -= 1;
            }
        } else if step.jump > 0 && to_start.abs() > numbers.take_off {
            intent.dir.x = steer(to_start, half.x); // first to where the jump begins
        } else if step.jump == 0 {
            intent.dir.x = steer(step.to.x - at.pos.x, half.x);
        } else if grounded.on_ground && vel.v.x.abs() < numbers.stands_below {
            // Jumps were tried from standing still, so it has stopped before this.
            intent.dir.x = steer(step.to.x - at.pos.x, half.x);
            runner.jump_buffer_left = runner.jump_buffer; // as the jump key does
            step.jump -= 1; // if there are more, they come in the air
        }
    }
}

/// System (Update): with the hitboxes on, the ways are drawn too: green where one
/// walks, yellow where one jumps.
pub fn show_ways(
    debug: Res<DebugDraw>,
    mut lines: ResMut<DebugLines>,
    finders: Query<(&Pathfinder, &GlobalTransform)>,
) {
    lines.0.clear();
    for (finder, at) in finders.iter().filter(|_| debug.hitboxes) {
        let mut from = at.pos;
        for step in &finder.way {
            let color = if step.jump > 0 { [255, 220, 60] } else { [90, 255, 120] };
            lines.0.push(DebugLine { from, to: step.to, color });
            from = step.to;
        }
    }
}
