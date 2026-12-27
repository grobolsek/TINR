//! Throwing at somebody who does not stand still: not at where the target is, but at
//! where it will be when the throw arrives.

use tinr_engine::prelude::*;

use crate::GRAVITY;

/// The length of a tick.
const DT: f32 = 1.0 / 60.0;
/// Throws that take longer than this many ticks are not considered.
const LONGEST: u32 = 90;

/// Someone to hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    pub at: Vec2,
    pub velocity: Vec2,
    /// The y at which it stands on the ground under it.
    pub ground: f32,
}

impl Target {
    /// Where it is `t` seconds from now, if it goes on like this: it keeps running,
    /// and in the air it falls until it is on the ground.
    pub fn after(&self, t: f32) -> Vec2 {
        let y = self.at.y + self.velocity.y * t + 0.5 * GRAVITY * t * t;
        Vec2::new(self.at.x + self.velocity.x * t, y.min(self.ground))
    }
}

/// A throw: how it begins, and how long it takes to get to its target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Throw {
    pub from: Vec2,
    pub velocity: Vec2,
    /// How strongly it is pulled down, in pixels per second².
    pub pull: f32,
    pub seconds: f32,
}

impl Throw {
    /// The throw from `from` that meets the target, thrown at most `strength` fast.
    ///
    /// For every tick from now on: where is the target then, and how fast would the
    /// throw have to be to be there at the same time? The first tick for which the
    /// strength is enough is the answer. None if it is too far away.
    pub fn at(target: &Target, from: Vec2, strength: f32, pull: f32) -> Option<Self> {
        (1..=LONGEST).find_map(|tick| {
            let seconds = tick as f32 * DT;
            let velocity = (target.after(seconds) - from - fall(pull, seconds)) / seconds;
            let strong_enough = velocity.length() <= strength;
            strong_enough.then_some(Self { from, velocity, pull, seconds })
        })
    }

    /// Where it is `t` seconds after it was thrown.
    pub fn after(&self, t: f32) -> Vec2 {
        self.from + self.velocity * t + fall(self.pull, t)
    }

    /// Points along its way, near enough to each other to look for walls in between.
    pub fn path(&self) -> Vec<Vec2> {
        let steps = (self.seconds / (4.0 * DT)).ceil();
        (0..=steps as i32).map(|i| self.after(self.seconds * i as f32 / steps)).collect()
    }
}

/// How far something falls in `t` seconds. One DT more than ½ · pull · t²: the game
/// speeds it up before it moves it, every tick.
fn fall(pull: f32, t: f32) -> Vec2 {
    Vec2::new(0.0, 0.5 * pull * t * (t + DT))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: Vec2 = Vec2::new(0.0, 0.0);

    #[test]
    fn it_meets_someone_who_runs() {
        let runs = |vx: f32| Target {
            at: Vec2::new(300.0, 0.0),
            velocity: Vec2::new(vx, 0.0),
            ground: 0.0,
        };
        for vx in [0.0, 260.0, -260.0] {
            let throw = Throw::at(&runs(vx), HERE, 900.0, 900.0).unwrap();
            let (sword, player) = (throw.after(throw.seconds), runs(vx).after(throw.seconds));
            assert!(sword.distance(player) < 0.1, "{sword} and {player} at {} s", throw.seconds);
            assert!(throw.velocity.length() <= 900.0);
        }
        // Thrown at where it is now, it would land behind it.
        let still = Throw::at(&runs(0.0), HERE, 900.0, 900.0).unwrap();
        assert!(still.after(still.seconds).distance(runs(260.0).after(still.seconds)) > 80.0);
    }

    #[test]
    fn someone_in_the_air_comes_down_again() {
        let jumps =
            Target { at: Vec2::new(250.0, -100.0), velocity: Vec2::new(0.0, -200.0), ground: 0.0 };
        assert!(jumps.after(0.1).y < -100.0, "still going up");
        assert_eq!(jumps.after(2.0).y, 0.0, "not through the ground");
        let throw = Throw::at(&jumps, HERE, 700.0, 900.0).unwrap();
        assert!(throw.after(throw.seconds).distance(jumps.after(throw.seconds)) < 0.1);
    }

    #[test]
    fn too_far_is_too_far() {
        let far = Target { at: Vec2::new(3000.0, 0.0), velocity: Vec2::ZERO, ground: 0.0 };
        assert_eq!(Throw::at(&far, HERE, 700.0, 900.0), None);
    }
}
