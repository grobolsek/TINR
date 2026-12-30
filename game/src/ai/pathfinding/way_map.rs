//! The level as a graph, and the quickest way through it.

use std::sync::Arc;

use tinr_engine::ai::a_star::a_star;
use tinr_engine::physics::collision::broad_phase::Aabb;
use tinr_engine::physics::collision::collider::WorldShape;
use tinr_engine::prelude::*;

use super::mover::{Mover, overlap};

/// An edge of the graph: a way to get to another spot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    pub to: usize,
    /// How many jumps it takes: 0 only walks, maybe off an edge; from 2 on, all but the
    /// first are in the air.
    pub jump: i32,
    /// How long it takes: what it costs.
    pub ticks: u32,
}

/// One part of a way: across the same ground, off an edge, or a jump.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    pub from: Vec2,
    pub to: Vec2,
    /// How many jumps are still to come.
    pub jump: i32,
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
        let (half, numbers) = (mover.half, mover.constants.pathfinding);
        // Spots: along the top of every box, where there is room to stand.
        let mut spots = Vec::new();
        let mut on = Vec::new(); // the box each spot is on
        for (i, b) in boxes.iter().enumerate() {
            let (left, right) = (b.min.x + numbers.edge, b.max.x - numbers.edge);
            let steps = ((right - left) / numbers.spacing).ceil().max(1.0);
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
        let reach = Vec2::new(mover.run_speed * numbers.jump_time, 0.0) + half;
        for (from, from_pos) in spots.iter().enumerate() {
            let area = Aabb {
                min: *from_pos - reach - Vec2::new(0.0, mover.highest_jump() + half.y),
                max: *from_pos + reach + Vec2::new(0.0, numbers.drop),
            };
            // A body at the edge of the area sticks out of it, and bumps into things there.
            let around = area.grown(half.max_element());
            let near: Vec<Aabb> = boxes.iter().filter(|b| b.overlaps(&around)).copied().collect();
            let inside = |p: &Vec2| Aabb { min: *p, max: *p }.overlaps(&area);
            let mine = &boxes[on[from]];
            let mut others: Vec<usize> = Vec::new();
            for to in (0..spots.len()).filter(|s| *s != from && inside(&spots[*s])) {
                let (to_pos, theirs) = (spots[to], &boxes[on[to]]);
                if on[to] == on[from] {
                    // On foot, if nothing stands in between.
                    let (middle, wide) =
                        ((*from_pos + to_pos) / 2.0, (to_pos.x - from_pos.x).abs() / 2.0);
                    let body = half + Vec2::new(wide - 0.5, -0.5);
                    if to.abs_diff(from) == 1 && !near.iter().any(|w| overlap(w, middle, body)) {
                        let ticks = (2.0 * wide / (mover.run_speed * mover.dt)).ceil() as u32;
                        moves[from].push(Move { to, jump: 0, ticks });
                    }
                    continue;
                }
                // What is in the way for sure: its own ground on the way down, the
                // other ground on the way up (it would hit its head on it).
                let (over, x) = if to_pos.y < from_pos.y - 1.0 {
                    (theirs, from_pos.x)
                } else {
                    (mine, to_pos.x)
                };
                if !(over.min.x..over.max.x).contains(&x) {
                    others.push(to);
                }
            }
            // Of every other ground only the nearest spots on each side: the rest of
            // it can be reached from there on foot.
            let ground_and_side = |s: &usize| (on[*s], spots[*s].x < from_pos.x);
            others.sort_by(|s, t| {
                let far = |s: &usize| (spots[*s].x - from_pos.x).abs();
                ground_and_side(s).cmp(&ground_and_side(t)).then(far(s).total_cmp(&far(t)))
            });
            for same in others.chunk_by(|s, t| ground_and_side(s) == ground_and_side(t)) {
                for to in same.iter().take(numbers.spots_tried).copied() {
                    // On foot if that is enough (never up), otherwise with a jump.
                    let fewest = if spots[to].y < from_pos.y - 1.0 { 1 } else { 0 };
                    let mut ways = fewest..=1 + mover.air_jumps;
                    let found = ways.find_map(|jump| {
                        let ticks = mover.try_move(&near, *from_pos, spots[to], jump)?;
                        // A jump that only just works is none: it never begins exactly
                        // at its spot.
                        let sure = [-numbers.take_off, numbers.take_off].into_iter().all(|x| {
                            let from = *from_pos + Vec2::new(x, 0.0);
                            mover.try_move(&near, from, spots[to], jump).is_some()
                        });
                        (sure || jump == 0).then_some(Move { to, jump, ticks })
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
        let height_counts = self.mover.constants.pathfinding.height_counts;
        self.best_spot(|spot| (spot.x - at.x).abs() + height_counts * (spot.y - at.y).abs())
    }

    /// The spot to get to `goal` from `from`: `keep_off` to the side of it if there is
    /// room for that, and rather on this side.
    fn spot_beside(&self, goal: Vec2, keep_off: f32, from: Vec2) -> Option<usize> {
        let numbers = self.mover.constants.pathfinding;
        self.best_spot(|spot| {
            let to = (*spot - goal).abs();
            let too_near = if to.x < keep_off { numbers.too_near * keep_off } else { 0.0 };
            let other_side = numbers.this_side * (spot.x - from.x).abs();
            to.x + numbers.height_counts * to.y + too_near + other_side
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
            far.x < keep_off && far.y < self.mover.constants.pathfinding.same_height
        };
        while nodes.last().is_some_and(taken) {
            nodes.pop();
        }
        let mut way: Vec<Step> = Vec::new();
        for pair in nodes.windows(2) {
            let jump = self.moves[pair[0]].iter().find(|m| m.to == pair[1]).map_or(0, |m| m.jump);
            way.push(Step { from: self.spots[pair[0]], to: self.spots[pair[1]], jump });
        }
        way.extend(nodes.last().and_then(|last| self.last_bit(*last, to, keep_off)));
        // Walking on over the same ground is one step.
        way.dedup_by(|next, step| {
            let same = step.jump == 0 && next.jump == 0 && step.from.y == next.to.y;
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
            m.jump == 0 && to.y == from.y && (to.x - from.x) * rest.x > 0.0
        };
        let numbers = self.mover.constants.pathfinding;
        let near =
            rest.y.abs() < numbers.same_height && rest.x.abs() < numbers.last_bit * numbers.spacing;
        let to = Vec2::new(goal.x - rest.x.signum() * keep_off, from.y);
        (near && rest.x.abs() > keep_off && self.moves[spot].iter().any(walks_there))
            .then_some(Step { from, to, jump: 0 })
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
