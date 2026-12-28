//! Finding the way over the whole level, with A*.
//!
//! The level is turned into a graph once (WayMap). Its nodes are spots to stand on,
//! its edges are moves from one spot to another: walking, dropping off an edge,
//! jumping. Every move was tried in a small simulation that takes the same steps as
//! a tick of the game, so whoever follows a way through the graph really gets there.
//! Someone with a Pathfinder looks for the quickest way with A* and follows it.

use std::sync::Arc;

use serde::Deserialize;
use tinr_engine::ai::a_star::a_star;
use tinr_engine::bevy_ecs::query::QueryData;
use tinr_engine::graphics::debug::{DebugLine, DebugLines};
use tinr_engine::physics::collision::broad_phase::Aabb;
use tinr_engine::physics::collision::collider::WorldShape;
use tinr_engine::physics::collision::sat::SLOP;
use tinr_engine::prelude::*;

use crate::{GRAVITY, MAX_FALL, Runner, move_towards};

/// Spots on the same ground are at most this far apart, in pixels.
const SPACING: f32 = 40.0;
/// How deep it drops at most, in pixels.
const DROP: f32 = 800.0;
/// Ground at most this much higher or lower is still the same ground, in pixels.
const SAME_HEIGHT: f32 = 6.0;
/// So far to the side of its spot can a jump begin, in pixels.
const TAKE_OFF: f32 = 4.0;
/// A move that takes longer than this is none, in seconds.
const LONGEST_MOVE: f32 = 2.5;
/// A new way is looked for this often, in seconds: the goal moves.
const PLAN_EVERY: f32 = 0.4;

// ---- the graph ------------------------------------------------------------------

/// What decides where someone can get to. Whoever has the same shares a WayMap.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Mover {
    half: Vec2,
    run_speed: f32,
    ground_accel: f32,
    air_accel: f32,
    jump_speed: f32,
    /// The length of a tick, in seconds: the simulation has to take the same steps as
    /// the game, and how long those are is up to the platform's Config.
    dt: f32,
}

/// An edge of the graph: a way to get to another spot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    pub to: usize,
    /// Starts with a jump; without it, it only walks, maybe off an edge.
    pub jump: bool,
    /// How long it takes: what it costs.
    pub ticks: u32,
}

/// The level as a graph, for one kind of Mover.
#[derive(Debug)]
pub struct WayMap {
    mover: Mover,
    /// Where one can stand: the position of the body's middle.
    pub spots: Vec<Vec2>,
    /// The moves from each spot.
    pub moves: Vec<Vec<Move>>,
}

impl WayMap {
    fn new(mover: Mover, boxes: &[Aabb]) -> Self {
        let half = mover.half;
        // Spots: along the top of every box, where there is room to stand.
        let mut spots = Vec::new();
        let mut on = Vec::new(); // the box each spot is on
        for (i, b) in boxes.iter().enumerate() {
            let (left, right) = (b.min.x + 4.0, b.max.x - 4.0);
            let steps = ((right - left) / SPACING).ceil().max(1.0);
            for step in 0..=steps as i32 {
                let x = left + (right - left) * step as f32 / steps;
                let spot = Vec2::new(x, b.min.y - half.y);
                if !boxes.iter().any(|b| overlap(b, spot, half - 0.5)) {
                    spots.push(spot);
                    on.push(i);
                }
            }
        }

        // Moves: to the next spot on the same ground, and to those on other ground
        // that a trial gets to.
        let mut moves = vec![Vec::new(); spots.len()];
        let reach = Vec2::new(mover.run_speed * 1.2, 0.0) + half;
        for (from, a) in spots.iter().enumerate() {
            let area = Aabb {
                min: *a - reach - Vec2::new(0.0, mover.highest_jump() + half.y),
                max: *a + reach + Vec2::new(0.0, DROP),
            };
            let near: Vec<Aabb> = boxes.iter().filter(|b| b.overlaps(&area)).copied().collect();
            let inside = |p: &Vec2| Aabb { min: *p, max: *p }.overlaps(&area);
            let mine = &boxes[on[from]];
            let mut others: Vec<usize> = Vec::new();
            for to in (0..spots.len()).filter(|s| *s != from && inside(&spots[*s])) {
                let (b, theirs) = (spots[to], &boxes[on[to]]);
                if on[to] == on[from] {
                    // On foot, if nothing stands in between.
                    let (middle, wide) = ((*a + b) / 2.0, (b.x - a.x).abs() / 2.0);
                    let body = half + Vec2::new(wide - 0.5, -0.5);
                    if to.abs_diff(from) == 1 && !near.iter().any(|w| overlap(w, middle, body)) {
                        let ticks = (2.0 * wide / (mover.run_speed * mover.dt)).ceil() as u32;
                        moves[from].push(Move { to, jump: false, ticks });
                    }
                    continue;
                }
                // What is in the way for sure: its own ground on the way down, the
                // other ground on the way up (it would hit its head on it).
                let (over, x) = if b.y < a.y - 1.0 { (theirs, a.x) } else { (mine, b.x) };
                if !(over.min.x..over.max.x).contains(&x) {
                    others.push(to);
                }
            }
            // Of every other ground only the two nearest spots on each side: the rest of
            // it can be reached from there on foot.
            let ground_and_side = |s: &usize| (on[*s], spots[*s].x < a.x);
            others.sort_by(|s, t| {
                let far = |s: &usize| (spots[*s].x - a.x).abs();
                ground_and_side(s).cmp(&ground_and_side(t)).then(far(s).total_cmp(&far(t)))
            });
            for same in others.chunk_by(|s, t| ground_and_side(s) == ground_and_side(t)) {
                for to in same.iter().take(2).copied() {
                    // On foot if that is enough (never up), otherwise with a jump.
                    let ways = if spots[to].y < a.y - 1.0 { &[true][..] } else { &[false, true] };
                    let found = ways.iter().find_map(|jump| {
                        let ticks = mover.try_move(&near, *a, spots[to], *jump)?;
                        // A jump that only just works is none: it never begins exactly
                        // at its spot.
                        let sure = [-TAKE_OFF, TAKE_OFF].into_iter().all(|x| {
                            let from = *a + Vec2::new(x, 0.0);
                            mover.try_move(&near, from, spots[to], *jump).is_some()
                        });
                        (sure || !jump).then_some(Move { to, jump: *jump, ticks })
                    });
                    moves[from].extend(found);
                }
            }
        }
        Self { mover, spots, moves }
    }

    /// The spot that is nearest to a body with its middle at `at`. Height counts more:
    /// the same ground a bit further away is nearer than the ledge above.
    fn spot_near(&self, at: Vec2) -> Option<usize> {
        self.best_spot(|spot| (spot.x - at.x).abs() + 8.0 * (spot.y - at.y).abs())
    }

    /// The spot to get to `goal` from `from`: `keep_off` to the side of it if there is
    /// room for that, and rather on this side.
    fn spot_beside(&self, goal: Vec2, keep_off: f32, from: Vec2) -> Option<usize> {
        self.best_spot(|spot| {
            let to = (*spot - goal).abs();
            let too_near = if to.x < keep_off { 2.0 * keep_off } else { 0.0 };
            to.x + 8.0 * to.y + too_near + 0.05 * (spot.x - from.x).abs()
        })
    }

    fn best_spot(&self, far: impl Fn(&Vec2) -> f32) -> Option<usize> {
        let nearer = |a: &(usize, &Vec2), b: &(usize, &Vec2)| far(a.1).total_cmp(&far(b.1));
        self.spots.iter().enumerate().min_by(nearer).map(|(i, _)| i)
    }

    /// The quickest way from one place to another (where a body's middle is); empty if
    /// it is there, or if there is none that takes at most `longest` seconds.
    fn way(&self, from: Vec2, to: Vec2, keep_off: f32, longest: f32) -> Vec<Step> {
        let ends = (self.spot_near(from), self.spot_beside(to, keep_off, from));
        let (Some(start), Some(goal)) = ends else { return Vec::new() };
        let mut nodes = a_star(
            start,
            goal,
            (longest / self.mover.dt) as u32,
            |spot| self.moves[spot].iter().map(|m| (m.to, m.ticks)).collect(),
            // At least the time to get that far to the side at full speed.
            |spot| {
                let far = (self.spots[spot].x - self.spots[goal].x).abs();
                (far / (self.mover.run_speed * self.mover.dt)) as u32
            },
        )
        .unwrap_or_default();
        // Where there is only room for one, it waits a step before that.
        let taken = |spot: &usize| {
            let far = (self.spots[*spot] - to).abs();
            far.x < keep_off && far.y < SAME_HEIGHT
        };
        while nodes.last().is_some_and(taken) {
            nodes.pop();
        }
        let mut way: Vec<Step> = Vec::new();
        for pair in nodes.windows(2) {
            let jump = self.moves[pair[0]].iter().any(|m| m.to == pair[1] && m.jump);
            way.push(Step { from: self.spots[pair[0]], to: self.spots[pair[1]], jump });
        }
        way.extend(nodes.last().and_then(|last| self.last_bit(*last, to, keep_off)));
        // Walking on over the same ground is one step.
        way.dedup_by(|next, step| {
            let same = !step.jump && !next.jump && step.from.y == next.to.y;
            if same {
                step.to = next.to;
            }
            same
        });
        way
    }

    /// From a spot next to `goal` until it is only `keep_off` away, if one gets there on
    /// foot: there could be a gap in between.
    fn last_bit(&self, spot: usize, goal: Vec2, keep_off: f32) -> Option<Step> {
        let from = self.spots[spot];
        let rest = goal - from;
        let walks_there = |m: &Move| {
            let to = self.spots[m.to];
            !m.jump && to.y == from.y && (to.x - from.x) * rest.x > 0.0
        };
        let near = rest.y.abs() < SAME_HEIGHT && rest.x.abs() < 2.0 * SPACING;
        let to = Vec2::new(goal.x - rest.x.signum() * keep_off, from.y);
        (near && rest.x.abs() > keep_off && self.moves[spot].iter().any(walks_there))
            .then_some(Step { from, to, jump: false })
    }
}

impl Mover {
    fn highest_jump(&self) -> f32 {
        self.jump_speed * self.jump_speed / (2.0 * GRAVITY)
    }

    /// Imagines the move from one spot to another: starts standing, maybe jumps, and
    /// keeps going towards `to`, like `follow_ways` does it. Every round is a tick of
    /// the game: move_runner, gravity, moving, being pushed out of what is solid. The
    /// number of ticks it takes, or None if it does not end there.
    fn try_move(&self, near: &[Aabb], from: Vec2, to: Vec2, jump: bool) -> Option<u32> {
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
fn steer(far: f32, slow_from: f32) -> f32 {
    (far / slow_from).clamp(-1.0, 1.0)
}

/// Whether a body with its middle at `at` is in the box.
fn overlap(b: &Aabb, at: Vec2, half: Vec2) -> bool {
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

/// Everything solid that never moves, as boxes.
fn boxes<'a>(
    solids: impl Iterator<Item = (&'a Collider, &'a Body, &'a GlobalTransform)>,
) -> Vec<Aabb> {
    let shapes: Vec<WorldShape> = solids
        .filter(|(collider, body, _)| body.is_static && !collider.sensor)
        .map(|(collider, _, t)| collider.shape.place(t))
        .collect();
    let mut boxes: Vec<Aabb> = shapes.iter().filter_map(Aabb::of).collect();
    // A plane (the floor of the test room) is endless: here it is a box that goes a bit
    // further than everything else.
    let mut all = Aabb { min: Vec2::splat(-1000.0), max: Vec2::splat(1000.0) };
    for b in &boxes {
        all = Aabb { min: all.min.min(b.min), max: all.max.max(b.max) };
    }
    for shape in &shapes {
        let WorldShape::Plane(plane) = shape else { continue };
        let (n, mut b) = (plane.normal, all.grown(1000.0));
        match () {
            _ if n.y < -0.5 => b.min.y = plane.point.y,
            _ if n.y > 0.5 => b.max.y = plane.point.y,
            _ if n.x > 0.5 => b.max.x = plane.point.x,
            _ => b.min.x = plane.point.x,
        }
        boxes.push(b);
    }
    boxes
}

/// The graphs of the level that is loaded: made when somebody first needs one,
/// and thrown away with the level.
#[derive(Resource, Default)]
pub struct WayMaps(Vec<Arc<WayMap>>);

impl WayMaps {
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// Every graph made so far.
    pub fn all(&self) -> &[Arc<WayMap>] {
        &self.0
    }

    fn for_mover(&mut self, mover: Mover, boxes: impl FnOnce() -> Vec<Aabb>) -> Arc<WayMap> {
        if let Some(map) = self.0.iter().find(|map| map.mover == mover) {
            return map.clone();
        }
        let map = Arc::new(WayMap::new(mover, &boxes()));
        self.0.push(map.clone());
        map
    }
}

// ---- following a way --------------------------------------------------------------

/// One part of a way: across the same ground, off an edge, or a jump.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    pub from: Vec2,
    pub to: Vec2,
    pub jump: bool,
}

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
    solids: Query<(&Collider, &Body, &GlobalTransform)>,
    mut maps: ResMut<WayMaps>,
    mut followers: Query<Follower>,
) {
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
            finder.plan_in = PLAN_EVERY;
        }
        // The next step that is not done yet.
        let is_done = |step: &Step| {
            grounded.on_ground
                && (step.to.x - at.pos.x).abs() < 6.0
                && (step.to.y - at.pos.y).abs() < SAME_HEIGHT
        };
        if finder.way.first().is_some_and(is_done) {
            finder.way.remove(0);
        }
        let Some(step) = finder.way.first_mut() else { continue }; // it is there

        let to_start = step.from.x - at.pos.x;
        if step.jump && to_start.abs() > TAKE_OFF {
            intent.dir.x = steer(to_start, half.x); // first to where the jump begins
        } else if !step.jump {
            intent.dir.x = steer(step.to.x - at.pos.x, half.x);
        } else if grounded.on_ground && vel.v.x.abs() < 40.0 {
            // Jumps were tried from standing still, so it has stopped before this.
            intent.dir.x = steer(step.to.x - at.pos.x, half.x);
            runner.jump_left = runner.jump_buffer; // as the jump key does
            step.jump = false; // what is left of this step is to get to its end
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
            let color = if step.jump { [255, 220, 60] } else { [90, 255, 120] };
            lines.0.push(DebugLine { from, to: step.to, color });
            from = step.to;
        }
    }
}
