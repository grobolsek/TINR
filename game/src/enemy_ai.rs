//! Enemy AI. It only decides: it fills the Intent (which way to go), asks the
//! Runner for a jump and starts the attack. Moving, jumping, turning, animating
//! and hurting are the same code as for the player.
//!
//! Every enemy has a Brain, a state machine: it is always in one Mode.
//!
//! Idle -> sees the player -> Chase -> close enough -> WindUp -> attacks -> Rest -> ...
//!
//! What makes the kinds of enemies different are the parts they have besides it:
//! - none (enemies/red): goes straight at the player, and jumps where a single jump
//!   gets it on (Chase <-> Jump),
//! - a Pathfinder (enemies/hunter): takes the quickest way over the whole level, with
//!   as many jumps as it takes, found with A* (pathfinding.rs),
//! - a Thrower (enemies/thrower): throws its weapon at where the player is going to be
//!   (aiming.rs), and then has to get it back (Fetch).

use serde::Deserialize;
use tinr_engine::bevy_ecs::query::QueryData;
use tinr_engine::physics::collision::broad_phase::Aabb;
use tinr_engine::physics::collision::ray::{RayHit, first_solid, inside};
use tinr_engine::prelude::*;

use crate::aiming::Throw;
use crate::combat::attack;
use crate::pathfinding::Pathfinder;
use crate::throwing::{Thrower, Thrown, target, throw};
use crate::{Facing, GRAVITY, Player, Runner, Weapon};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    /// Does not know where the player is: stands.
    #[default]
    Idle,
    /// Walks towards the player, as far as there is ground.
    Chase,
    /// On its way to the spot it picked (`Brain::land_x`), through the air.
    Jump,
    /// Close enough: stands still for a moment, so that the player can react.
    WindUp,
    /// Has attacked: stands still, the player's chance to hit back.
    Rest,
    /// Has thrown its weapon: goes to where it lies.
    Fetch,
}

/// How an enemy thinks. The settings come from data, and none has a default.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brain {
    /// How far it sees the player, to the sides and up or down, in pixels.
    pub sight: Vec2,
    /// Keeps after the player for this many seconds when it cannot see it any more.
    pub memory: f32,
    /// Attacks when the player is at most this far to the side.
    pub attack_range: f32,
    /// Seconds between stopping and attacking.
    pub wind_up: f32,
    /// Seconds from the start of an attack until it does something again.
    pub rest: f32,
    /// Jumps over gaps and goes up and down steps, as high as its Runner jumps.
    /// Without it, it never leaves the ground it stands on.
    pub jumps: bool,
    #[serde(skip)]
    pub mode: Mode,
    /// Seconds left of WindUp or Rest.
    #[serde(skip)]
    pub timer: f32,
    /// Seconds left until it forgets the player.
    #[serde(skip)]
    pub remembers: f32,
    /// Where a Jump goes to, along x.
    #[serde(skip)]
    pub land_x: f32,
    /// Where its last Jump of this chase began.
    #[serde(skip)]
    pub came_from: Option<Vec2>,
}

impl Brain {
    /// The chase is over: it does not know where the player is.
    fn give_up(&mut self) {
        self.mode = Mode::Idle;
        self.came_from = None;
    }
}

/// How near its middle comes to an edge: it stops well before it...
const STOP_BEFORE_EDGE: f32 = 24.0;
/// ...but one that jumps goes right up to it, because from there it gets further.
const JUMP_BEFORE_EDGE: f32 = 6.0;

/// What it takes to think: what an enemy decides about, and what it senses.
#[derive(QueryData)]
#[query_data(mutable)]
pub struct Thinker {
    me: Entity,
    brain: &'static mut Brain,
    intent: &'static mut Intent,
    facing: &'static mut Facing,
    runner: &'static mut Runner,
    finder: Option<&'static mut Pathfinder>,
    throws: Has<Thrower>,
    grounded: &'static Grounded,
    collider: &'static Collider,
    at: &'static GlobalTransform,
}

/// System (Decide, before anything reads the Intent).
pub fn think(
    time: Res<Time>,
    players: Query<(&GlobalTransform, &Grounded, &Velocity), With<Player>>,
    solids: Query<Solid>,
    held: Query<(&Weapon, &Body, &ChildOf)>,
    thrown: Query<(&Thrown, &Collider, &GlobalTransform)>,
    mut enemies: Query<Thinker>,
    mut commands: Commands,
) {
    let dt = time.dt as f32;
    let player = players.iter().next().map(|(t, g, v)| (t.pos, g.on_ground, v.v));

    for mut enemy in &mut enemies {
        let (me, at, on_ground) = (enemy.me, enemy.at.pos, enemy.grounded.on_ground);
        let half = enemy.collider.half_size(enemy.at.scale);
        enemy.intent.dir = Vec2::ZERO; // stands, unless it decides to go somewhere below
        enemy.brain.timer = (enemy.brain.timer - dt).max(0.0);

        // 1. Something started is finished, wherever the player is now.
        match enemy.brain.mode {
            Mode::WindUp if enemy.brain.timer == 0.0 => {
                let strike = if enemy.throws { throw } else { attack };
                commands.queue(move |world: &mut World| strike(world, me));
                enemy.brain.mode = Mode::Rest;
                enemy.brain.timer = enemy.brain.rest;
                continue;
            }
            Mode::WindUp | Mode::Rest if enemy.brain.timer > 0.0 => continue,
            Mode::Jump if !on_ground => {
                // Towards its spot, slower when it is nearly above it.
                enemy.intent.dir.x = ((enemy.brain.land_x - at.x) / half.x).clamp(-1.0, 1.0);
                continue;
            }
            _ if enemy.finder.is_some() && !on_ground => continue, // follow_ways steers it
            _ => {}
        }
        let old_goal = enemy.finder.as_mut().and_then(|finder| finder.goal.take());

        // 2. Whoever has thrown its weapon gets it back, before anything else.
        let weapon = held.iter().find(|(_, _, child_of)| child_of.parent() == me);
        if enemy.throws && weapon.is_none() {
            enemy.brain.mode = Mode::Fetch;
            let mine = thrown.iter().find(|(thrown, _, _)| thrown.by == me && thrown.landed);
            if let Some((_, collider, lies)) = mine {
                // Its tip is in the ground.
                let along = Vec2::from_angle(lies.rot) * collider.half_size(lies.scale).x;
                let eyes = Eyes::new(at, half, Vec2::splat(200.0), solids.iter());
                enemy.go_to(&eyes, lies.pos + along - Vec2::new(0.0, half.y), true);
            }
            continue;
        }

        // 3. Does it know where the player is? It sees it (near enough and no wall in
        // between), or it has seen it a moment ago.
        let near = player.is_some_and(|(p, ..)| (p - at).abs().cmple(enemy.brain.sight).all());
        let knows = near || enemy.brain.remembers > 0.0;
        let Some((player, player_stands, velocity)) = player.filter(|_| knows) else {
            enemy.brain.give_up();
            continue;
        };
        let eyes = Eyes::new(at, half, enemy.brain.sight.max(Vec2::splat(200.0)), solids.iter());
        let sees = near && eyes.look(at, player).is_none();
        enemy.brain.remembers =
            if sees { enemy.brain.memory } else { (enemy.brain.remembers - dt).max(0.0) };
        if !sees && enemy.brain.remembers == 0.0 {
            enemy.brain.give_up();
            continue;
        }

        let to = player - at;
        let on_its_head = to.x.abs() < 2.0 * half.x && (to.y - 2.0 * half.y).abs() < SAME_HEIGHT;
        if on_its_head && on_ground {
            // Nothing to hit there. Down again, the way it looks, if there is no wall.
            if eyes.wall_ahead(enemy.facing.dir) {
                enemy.facing.dir *= -1.0;
            }
            enemy.intent.dir.x = enemy.facing.dir;
            continue;
        }

        // 4. Close enough: attack.
        enemy.facing.dir = to.x.signum();
        let can_hit = match weapon.filter(|_| enemy.throws) {
            // A throw: if there is one that gets there, with nothing in its way.
            Some((weapon, body, _)) => {
                let target = target(player, velocity, |a, b| eyes.look(a, b).map(|hit| hit.point));
                Throw::at(&target, at, weapon.throw_speed, GRAVITY * body.gravity_scale, dt)
                    .is_some_and(|throw| eyes.are_free(&throw.path()))
            }
            // A strike does not reach a player who stands on something higher or lower;
            // one in the air comes down again.
            None => !player_stands || to.y.abs() < half.y,
        };
        if sees && can_hit && to.x.abs() <= enemy.brain.attack_range {
            enemy.brain.mode = Mode::WindUp;
            enemy.brain.timer = enemy.brain.wind_up;
            continue;
        }

        // 5. Go there. A way is planned to where the player stands, or stood before it
        // jumped.
        enemy.brain.mode = Mode::Chase;
        let place = match old_goal {
            Some(old) if !player_stands => old,
            _ => player,
        };
        enemy.go_to(&eyes, place, player_stands);
    }
}

impl ThinkerItem<'_, '_> {
    /// Takes a step towards `place` (where a body's middle is): along a planned way
    /// with a Pathfinder; otherwise on foot if the way is free, and if it is not, or
    /// the place is higher (`stands` on something), by jumping, if there is a spot to
    /// land on.
    fn go_to(&mut self, eyes: &Eyes, place: Vec2, stands: bool) {
        if let Some(finder) = &mut self.finder {
            finder.goal = Some(place); // follow_ways does the rest
            // Next to the player, not onto its head.
            finder.keep_off = if self.brain.mode == Mode::Chase { 2.0 * eyes.half.x } else { 0.0 };
            return;
        }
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
                    self.runner.jump_left = self.runner.jump_buffer; // as the jump key does
                }
                return;
            }
        }
        if free && (place.x - at.x).abs() > half.x / 2.0 {
            self.intent.dir.x = dir; // not when it is right above or below it
        }
    }
}

/// What an enemy looks at to find its way.
type Solid = (&'static Collider, &'static Body, &'static GlobalTransform);

/// Ground at most this much higher or lower is still the ground it is on.
const SAME_HEIGHT: f32 = 8.0;

/// An enemy's eyes: where it is, half its size, and the solid things around it
/// that never move.
struct Eyes<'a> {
    at: Vec2,
    half: Vec2,
    solids: Vec<(&'a Collider, &'a Body, &'a GlobalTransform)>,
}

impl<'a> Eyes<'a> {
    /// `reach`: how far around `at` it looks. What is there is collected once, so
    /// that every look after that has little to go through.
    fn new(
        at: Vec2,
        half: Vec2,
        reach: Vec2,
        all: impl Iterator<Item = (&'a Collider, &'a Body, &'a GlobalTransform)>,
    ) -> Self {
        let area = Aabb { min: at - reach, max: at + reach };
        let is_near = |(c, body, t): &(&Collider, &Body, &GlobalTransform)| {
            body.is_static
                && !c.sensor
                && Aabb::of(&c.shape.place(t)).is_none_or(|b| b.overlaps(&area))
        };
        Self { at, half, solids: all.filter(is_near).collect() }
    }

    /// The first solid on the straight line from one point to another.
    fn look(&self, from: Vec2, to: Vec2) -> Option<RayHit> {
        first_solid(self.solids.iter().copied(), from, to)
    }

    /// Whether nothing solid is on the way along these points.
    fn are_free(&self, points: &[Vec2]) -> bool {
        points.windows(2).all(|p| self.look(p[0], p[1]).is_none())
    }

    /// Whether there is ground to step on `far` ahead of its middle.
    fn ground_ahead(&self, dir: f32, far: f32) -> bool {
        let ahead = self.at + Vec2::new(dir * far, 0.0);
        self.look(ahead, ahead + Vec2::new(0.0, self.half.y + 16.0)).is_some()
    }

    /// Whether something is in its way: at its feet (a step) or at its head (a
    /// low ceiling).
    fn wall_ahead(&self, dir: f32) -> bool {
        [self.half.y - SAME_HEIGHT, -self.half.y + 4.0].into_iter().any(|y| {
            let from = self.at + Vec2::new(0.0, y);
            self.look(from, from + Vec2::new(dir * (self.half.x + 8.0), 0.0)).is_some()
        })
    }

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
