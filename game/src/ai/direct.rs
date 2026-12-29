//! Straight there, one jump at a time (enemies/red). It does not plan a way with several
//! jumps: it decides again after every landing.

use tinr_engine::physics::collision::ray::inside;
use tinr_engine::prelude::*;

use super::brain::Mode;
use super::eyes::{Eyes, SAME_HEIGHT};
use super::think::ThinkerItem;
use crate::GRAVITY;
use crate::characters::runner::Runner;

/// How near its middle comes to an edge: it stops well before it...
const STOP_BEFORE_EDGE: f32 = 24.0;
/// ...but one that jumps goes right up to it, because from there it gets further.
const JUMP_BEFORE_EDGE: f32 = 6.0;

impl ThinkerItem<'_, '_> {
    /// Takes a step towards `place` (where a body's middle is): on foot if the way is
    /// free, and if it is not, or the place is higher (`stands` on something), by
    /// jumping, if there is a spot to land on.
    pub(super) fn go_straight_to(&mut self, eyes: &Eyes, place: Vec2, stands: bool) {
        let (at, half) = (eyes.at, eyes.half);
        let (dir, jumps) = ((place.x - at.x).signum(), self.brain.jumps);
        let edge = if jumps { JUMP_BEFORE_EDGE } else { STOP_BEFORE_EDGE };
        let free = eyes.ground_ahead(dir, edge) && !eyes.wall_ahead(dir);
        let higher = stands && place.y < at.y - half.y;
        if jumps && self.grounded.on_ground && (!free || higher) {
            let mut spot = eyes.landing(&self.runner, dir, free, place);
            if spot.is_none() && higher {
                // The way up can start on the other side, but not where it came from.
                spot = eyes.landing(&self.runner, -dir, true, place);
                let from = self.brain.came_from;
                let back = |s: &Vec2| from.is_some_and(|from| s.distance(from) < 4.0 * half.x);
                spot = spot.filter(|s| !back(s));
            }
            if let Some(spot) = spot {
                self.brain.mode = Mode::Jump;
                self.brain.land_x = spot.x;
                self.brain.came_from = Some(at);
                let way = spot - at;
                self.intent.dir.x = way.x.signum();
                // Down to right next to it, walking on is enough.
                if way.y < SAME_HEIGHT || way.x.abs() > 2.5 * half.x {
                    self.runner.jump_buffer_left = self.runner.jump_buffer; // as the jump key does
                }
                return;
            }
        }
        if free && (place.x - at.x).abs() > half.x / 2.0 {
            self.intent.dir.x = dir; // not when it is right above or below it
        }
    }
}

impl Eyes<'_> {
    /// Where its middle would be after a jump towards `dir`: it looks down from as
    /// high as it can jump, at spots further and further ahead, and takes the first
    /// one that is not the ground it is on, nor the player's head. None if there is
    /// nothing it can reach. With `only_up`, only higher spots count.
    fn landing(&self, runner: &Runner, dir: f32, only_up: bool, player: Vec2) -> Option<Vec2> {
        let feet = self.at.y + self.half.y;
        let speed = runner.jump_speed;
        let highest = 0.85 * speed * speed / (2.0 * GRAVITY); // a bit less than it can
        let mut past_an_edge = false;
        for step in 2..12 {
            let far = self.half.x * step as f32;
            let x = self.at.x + dir * far;
            let top = Vec2::new(x, feet - highest);
            if self.solids.iter().any(|(c, _, t)| inside(&c.shape.place(t), top)) {
                return None; // a wall higher than it can jump
            }
            let Some(ground) = self.look(top, Vec2::new(x, feet + highest)) else {
                past_an_edge = true; // nothing, or so deep that it could not get out again
                continue;
            };
            let up = feet - ground.point.y; // how much higher that is; below 0 is lower
            if (up.abs() < SAME_HEIGHT && !past_an_edge) || (only_up && up < SAME_HEIGHT) {
                continue; // still the ground it is on
            }
            // The time until it has come down again to that height, and how far that is.
            let seconds = (speed + (speed * speed - 2.0 * GRAVITY * up).sqrt()) / GRAVITY;
            if far > 0.9 * runner.run_speed * seconds {
                return None; // too far, and so is everything after it
            }
            let spot = Vec2::new(x, ground.point.y - self.half.y);
            // Onto something high it comes up beside the player, and pushes it back.
            let on_its_head =
                up < 2.0 * self.half.y && (spot - player).abs().cmplt(2.0 * self.half).all();
            if !on_its_head && self.fits(spot) && self.can_rise(up) {
                return Some(spot);
            }
        }
        None
    }

    /// Whether there is room for it to stand with its middle at `spot`.
    fn fits(&self, spot: Vec2) -> bool {
        let up = Vec2::new(0.0, self.half.y);
        self.look(spot + up * 0.9, spot - up).is_none()
    }

    /// Whether nothing is above its head for a jump onto something `up` higher.
    fn can_rise(&self, up: f32) -> bool {
        let rise = Vec2::new(0.0, self.half.y + up.max(0.0) + SAME_HEIGHT);
        [-0.9, 0.9].into_iter().all(|side| {
            let from = self.at + Vec2::new(self.half.x * side, 0.0);
            self.look(from, from - rise).is_none()
        })
    }
}
