//! Broad phase: bounding boxes and the pairs that might touch.
//!
//! Cheap and too generous on purpose: every pair it returns still goes through
//! the separating axis test. Planes have no bounding box; they are kept apart
//! and paired with every collider.

use bevy_ecs::prelude::*;

use super::collider::{Collider, WorldShape};
use super::sat::SLOP;
use crate::Vec2;
use crate::runtime::determinism::Seq;
use crate::scene::transform::GlobalTransform;

/// An axis-aligned box around a shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec2,
    pub max: Vec2,
}

impl Aabb {
    /// The box around a placed shape; None for a plane (it is infinite).
    pub fn of(shape: &WorldShape) -> Option<Aabb> {
        match shape {
            WorldShape::Circle(c) => Some(Aabb {
                min: c.center - Vec2::splat(c.radius),
                max: c.center + Vec2::splat(c.radius),
            }),
            WorldShape::Rect(r) => {
                let [ax, ay] = r.axes;
                // How far the box reaches along world x and y once it's turned.
                let ext = ax.abs() * r.half_size.x + ay.abs() * r.half_size.y;
                Some(Aabb { min: r.center - ext, max: r.center + ext })
            }
            WorldShape::Plane(_) => None,
        }
    }

    /// This box made bigger by `by` on every side.
    pub fn grown(&self, by: f32) -> Aabb {
        Aabb { min: self.min - Vec2::splat(by), max: self.max + Vec2::splat(by) }
    }

    /// They overlap when they overlap on x *and* on y. Touching edges count, so
    /// the exact test still gets to decide.
    pub fn overlaps(&self, other: &Aabb) -> bool {
        self.min.x <= other.max.x
            && other.min.x <= self.max.x
            && self.min.y <= other.max.y
            && other.min.y <= self.max.y
    }
}

/// The colliders of this tick, ready to be paired, with sweep and prune:
/// boxes sorted by their left edge, then each one compared only with the boxes
/// after it whose left edge is not yet past its right edge. Far-apart things are
/// never compared, so a scene spread out sideways costs about n log n, not n².
#[derive(Resource, Default)]
pub struct BroadPhase {
    boxes: Vec<(Entity, Seq, Aabb)>,
    planes: Vec<(Entity, Seq)>,
}

impl BroadPhase {
    pub fn clear(&mut self) {
        self.boxes.clear();
        self.planes.clear();
    }

    pub fn insert(&mut self, entity: Entity, seq: Seq, aabb: Aabb) {
        self.boxes.push((entity, seq, aabb));
    }

    pub fn insert_plane(&mut self, entity: Entity, seq: Seq) {
        self.planes.push((entity, seq));
    }

    /// Every pair that might touch, once each, the lower Seq first, in the same
    /// order on every run.
    pub fn pairs(&self) -> Vec<(Entity, Entity)> {
        // Sort: by left edge; Seq breaks ties so the order never depends on
        // the order things were inserted in.
        let mut sorted: Vec<&(Entity, Seq, Aabb)> = self.boxes.iter().collect();
        sorted.sort_by(|a, b| a.2.min.x.total_cmp(&b.2.min.x).then(a.1.cmp(&b.1)));

        let mut pairs: Vec<((Seq, Entity), (Seq, Entity))> = Vec::new();
        // Sweep and prune.
        for (i, &&(e, seq, aabb)) in sorted.iter().enumerate() {
            for &&(other, other_seq, other_aabb) in &sorted[i + 1..] {
                if other_aabb.min.x > aabb.max.x {
                    break; // this one and every later one start further right
                }
                if aabb.overlaps(&other_aabb) {
                    pairs.push(ordered((seq, e), (other_seq, other)));
                }
            }
        }
        // Planes are endless: paired with every box (never with each other).
        for &(plane, plane_seq) in &self.planes {
            for &(e, seq, _) in &self.boxes {
                pairs.push(ordered((plane_seq, plane), (seq, e)));
            }
        }

        pairs.sort_by_key(|(a, b)| (a.0, b.0));
        pairs.into_iter().map(|(a, b)| (a.1, b.1)).collect()
    }
}

/// The one with the lower Seq first.
fn ordered(a: (Seq, Entity), b: (Seq, Entity)) -> ((Seq, Entity), (Seq, Entity)) {
    if a.0 <= b.0 { (a, b) } else { (b, a) }
}

/// System: fill the broad phase from where the colliders are now.
pub fn rebuild(
    mut broad: ResMut<BroadPhase>,
    colliders: Query<(Entity, &Seq, &GlobalTransform, &Collider)>,
) {
    broad.clear();
    for (e, seq, global, collider) in &colliders {
        match Aabb::of(&collider.shape.place(global)) {
            // Grown by SLOP, so shapes that only rest against each other are paired.
            Some(aabb) => broad.insert(e, *seq, aabb.grown(SLOP)),
            None => broad.insert_plane(e, *seq),
        }
    }
}
