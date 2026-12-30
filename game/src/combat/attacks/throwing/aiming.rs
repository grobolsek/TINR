//! Throwing at somebody who does not stand still: not at where the target is, but at
//! where it will be when the throw arrives.

use tinr_engine::prelude::*;

use crate::constants::Constants;

/// Someone to hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    pub at: Vec2,
    pub velocity: Vec2,
    /// The y at which it stands on the ground under it.
    pub ground: f32,
    /// How strongly it is pulled down, in pixels per second².
    pub pull: f32,
}

impl Target {
    /// Where it is `t` seconds from now, if it goes on like this: it keeps running,
    /// and in the air it falls until it is on the ground.
    pub fn after(&self, t: f32) -> Vec2 {
        let y = self.at.y + self.velocity.y * t + 0.5 * self.pull * t * t;
        Vec2::new(self.at.x + self.velocity.x * t, y.min(self.ground))
    }
}

/// A player to throw at. `look` gives the first solid point on a line: the ground
/// under a player that is in the air.
pub fn target(
    at: Vec2,
    velocity: Vec2,
    constants: &Constants,
    mut look: impl FnMut(Vec2, Vec2) -> Option<Vec2>,
) -> Target {
    let numbers = &constants.throwing;
    let below = at + Vec2::new(0.0, numbers.ground_within);
    let ground = look(at, below).map_or(f32::MAX, |p| p.y - numbers.player_half);
    Target { at, velocity, ground, pull: constants.world.gravity }
}

/// A throw: how it begins, and how long it takes to get to its target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Throw {
    pub from: Vec2,
    pub velocity: Vec2,
    /// How strongly it is pulled down, in pixels per second².
    pub pull: f32,
    pub seconds: f32,
    /// The length of a tick, in seconds: how far it falls depends on it a bit.
    pub dt: f32,
}

impl Throw {
    /// The throw from `from` that meets the target, thrown at most `strength` fast.
    ///
    /// For every tick from now on: where is the target then, and how fast would the
    /// throw have to be to be there at the same time? The first tick for which the
    /// strength is enough is the answer. None if it is too far away: if it takes longer
    /// than `longest` seconds. `dt` is the length of a tick (Time.fixed_dt).
    pub fn at(
        target: &Target,
        from: Vec2,
        strength: f32,
        pull: f32,
        dt: f32,
        longest: f32,
    ) -> Option<Self> {
        (1..=(longest / dt).round() as u32).find_map(|tick| {
            let seconds = tick as f32 * dt;
            let velocity = (target.after(seconds) - from - fall(pull, seconds, dt)) / seconds;
            let strong_enough = velocity.length() <= strength;
            strong_enough.then_some(Self { from, velocity, pull, seconds, dt })
        })
    }

    /// Where it is `t` seconds after it was thrown.
    pub fn after(&self, t: f32) -> Vec2 {
        self.from + self.velocity * t + fall(self.pull, t, self.dt)
    }

    /// Points along its way, at most `step` seconds apart: near enough to each other to
    /// look for walls in between.
    pub fn path(&self, step: f32) -> Vec<Vec2> {
        let steps = (self.seconds / step).ceil();
        (0..=steps as i32).map(|i| self.after(self.seconds * i as f32 / steps)).collect()
    }
}

/// How far something falls in `t` seconds, in ticks of `dt`. One dt more than
/// ½ · pull · t²: the game speeds it up before it moves it, every tick.
fn fall(pull: f32, t: f32, dt: f32) -> Vec2 {
    Vec2::new(0.0, 0.5 * pull * t * (t + dt))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: Vec2 = Vec2::new(0.0, 0.0);
    const DT: f32 = 1.0 / 60.0;
    const LONGEST: f32 = 1.5;
    const GRAVITY: f32 = 1800.0;

    fn stands_at(x: f32) -> Target {
        Target { at: Vec2::new(x, 0.0), velocity: Vec2::ZERO, ground: 0.0, pull: GRAVITY }
    }

    #[test]
    fn it_meets_someone_who_runs() {
        let runs = |vx: f32| Target {
            at: Vec2::new(300.0, 0.0),
            velocity: Vec2::new(vx, 0.0),
            ground: 0.0,
            pull: GRAVITY,
        };
        for vx in [0.0, 260.0, -260.0] {
            let throw = Throw::at(&runs(vx), HERE, 900.0, 900.0, DT, LONGEST).unwrap();
            let (sword, player) = (throw.after(throw.seconds), runs(vx).after(throw.seconds));
            assert!(sword.distance(player) < 0.1, "{sword} and {player} at {} s", throw.seconds);
            assert!(throw.velocity.length() <= 900.0);
        }
        // Thrown at where it is now, it would land behind it.
        let still = Throw::at(&runs(0.0), HERE, 900.0, 900.0, DT, LONGEST).unwrap();
        assert!(still.after(still.seconds).distance(runs(260.0).after(still.seconds)) > 80.0);
    }

    #[test]
    fn someone_in_the_air_comes_down_again() {
        let jumps = Target {
            at: Vec2::new(250.0, -100.0),
            velocity: Vec2::new(0.0, -200.0),
            ground: 0.0,
            pull: GRAVITY,
        };
        assert!(jumps.after(0.1).y < -100.0, "still going up");
        assert_eq!(jumps.after(2.0).y, 0.0, "not through the ground");
        let throw = Throw::at(&jumps, HERE, 700.0, 900.0, DT, LONGEST).unwrap();
        assert!(throw.after(throw.seconds).distance(jumps.after(throw.seconds)) < 0.1);
    }

    #[test]
    fn too_far_is_too_far() {
        let far = stands_at(3000.0);
        assert_eq!(Throw::at(&far, HERE, 700.0, 900.0, DT, LONGEST), None);
    }

    #[test]
    fn it_arrives_at_any_tick_rate() {
        let target = stands_at(300.0);
        for hz in [30.0, 60.0, 144.0] {
            let dt = 1.0 / hz;
            let throw = Throw::at(&target, HERE, 900.0, 900.0, dt, LONGEST).unwrap();
            // Tick by tick, as the game does it: first faster, then moved.
            let (mut at, mut v) = (HERE, throw.velocity);
            for _ in 0..(throw.seconds / dt).round() as u32 {
                v.y += throw.pull * dt;
                at += v * dt;
            }
            assert!(at.distance(target.at) < 0.1, "at {hz} Hz it gets to {at}");
        }
    }
}
