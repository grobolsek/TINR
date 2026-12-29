//! The level as a graph, and the quickest way through it.

use std::sync::Arc;

use tinr_engine::ai::a_star::a_star;
use tinr_engine::physics::collision::broad_phase::Aabb;
use tinr_engine::physics::collision::collider::WorldShape;
use tinr_engine::prelude::*;

use super::mover::{Mover, overlap};

/// Spots on the same ground are at most this far apart, in pixels.
const SPACING: f32 = 40.0;
/// How deep it drops at most, in pixels.
const DROP: f32 = 800.0;
/// Ground at most this much higher or lower is still the same ground, in pixels.
pub(super) const SAME_HEIGHT: f32 = 6.0;
/// So far to the side of its spot can a jump begin, in pixels.
pub(super) const TAKE_OFF: f32 = 4.0;

/// An edge of the graph: a way to get to another spot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    pub to: usize,
    /// Starts with a jump; without it, it only walks, maybe off an edge.
    pub jump: bool,
    /// How long it takes: what it costs.
    pub ticks: u32,
}

/// One part of a way: across the same ground, off an edge, or a jump.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    pub from: Vec2,
    pub to: Vec2,
    pub jump: bool,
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
            // A body at the edge of the area sticks out of it, and bumps into things there.
            let around = area.grown(half.max_element());
            let near: Vec<Aabb> = boxes.iter().filter(|b| b.overlaps(&around)).copied().collect();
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
    pub(super) fn way(&self, from: Vec2, to: Vec2, keep_off: f32, longest: f32) -> Vec<Step> {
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

/// Everything solid that never moves, as boxes.
pub(super) fn boxes<'a>(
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

    pub(super) fn for_mover(
        &mut self,
        mover: Mover,
        boxes: impl FnOnce() -> Vec<Aabb>,
    ) -> Arc<WayMap> {
        if let Some(map) = self.0.iter().find(|map| map.mover == mover) {
            return map.clone();
        }
        let map = Arc::new(WayMap::new(mover, &boxes()));
        self.0.push(map.clone());
        map
    }
}
