//! Narrow phase: the separating axis test for every pair of shapes.
//!
//! Every pair answers the same question: do they overlap, and if so, which way
//! and how deep. One file per pair of shapes.

pub mod circle_circle;
pub mod circle_plane;
pub mod circle_rect;
pub mod rect_plane;
pub mod rect_rect;

use super::collider::WorldShape;
use crate::Vec2;

/// Shapes closer than this still count as touching (a negative depth down to
/// -SLOP). Without it, a body pushed out to rest exactly against the ground
/// would stop touching it every other tick: Grounded would flicker and Hit /
/// HitEnd would fire again and again. Only a positive depth is pushed out.
pub const SLOP: f32 = 0.01;

/// Two shapes touch: `normal` points from a to b (unit length), `depth` is how
/// far they overlap along it (down to -SLOP when they only rest against each
/// other), `point` is where they touch (for spin).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contact {
    pub normal: Vec2,
    pub depth: f32,
    pub point: Vec2,
}

impl Contact {
    /// The same contact seen from b: the normal points the other way.
    pub fn flipped(self) -> Self {
        Self { normal: -self.normal, ..self }
    }
}

/// A shape's shadow on an axis: from `min` to `max`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projection {
    pub min: f32,
    pub max: f32,
}

impl Projection {
    /// How much two shadows overlap; 0 or less means there is a gap.
    pub fn overlap(&self, other: &Projection) -> f32 {
        self.max.min(other.max) - self.min.max(other.min)
    }
}

/// The shadow of a shape on `axis` (unit length): its centre's projection ± its
/// radius along the axis. A plane's shadow is endless, except along its own
/// normal, where it ends at the plane.
pub fn project(shape: &WorldShape, axis: Vec2) -> Projection {
    match shape {
        WorldShape::Circle(c) => {
            let center = c.center.dot(axis);
            Projection { min: center - c.radius, max: center + c.radius }
        }
        WorldShape::Rect(r) => {
            let center = r.center.dot(axis);
            let [ax, ay] = r.axes;
            let reach = r.half_size.x * ax.dot(axis).abs() + r.half_size.y * ay.dot(axis).abs();
            Projection { min: center - reach, max: center + reach }
        }
        WorldShape::Plane(p) => {
            let along = p.normal.dot(axis);
            let at = p.point.dot(axis);
            if (along.abs() - 1.0).abs() > 1e-6 {
                Projection { min: f32::NEG_INFINITY, max: f32::INFINITY }
            } else if along > 0.0 {
                // The solid side is behind the normal.
                Projection { min: f32::NEG_INFINITY, max: at }
            } else {
                Projection { min: at, max: f32::INFINITY }
            }
        }
    }
}

/// Where a shape is, for telling which way a normal points.
fn center(shape: &WorldShape) -> Vec2 {
    match shape {
        WorldShape::Circle(c) => c.center,
        WorldShape::Rect(r) => r.center,
        WorldShape::Plane(p) => p.point,
    }
}

/// The separating axis test itself: if any axis shows a gap, None; otherwise
/// the axis with the smallest overlap, pointing from a to b, and that overlap.
/// On a tie the first axis wins, so every run pushes the same way.
pub fn smallest_overlap(a: &WorldShape, b: &WorldShape, axes: &[Vec2]) -> Option<(Vec2, f32)> {
    let mut best: Option<(Vec2, f32)> = None;
    for &axis in axes {
        let Some(axis) = axis.try_normalize() else { continue };
        let overlap = project(a, axis).overlap(&project(b, axis));
        if overlap <= -SLOP {
            return None; // a separating axis: they do not touch
        }
        if best.is_none_or(|(_, depth)| overlap < depth) {
            best = Some((axis, overlap));
        }
    }
    let (axis, depth) = best?;
    let from_a_to_b = if (center(b) - center(a)).dot(axis) < 0.0 { -axis } else { axis };
    Some((from_a_to_b, depth))
}

/// Picks the right test for the two shapes. A pair given the other way round
/// (rect, circle) uses the same test with the contact flipped.
pub fn contact(a: &WorldShape, b: &WorldShape) -> Option<Contact> {
    use WorldShape::*;
    match (a, b) {
        (Circle(a), Circle(b)) => circle_circle::circle_circle(a, b),
        (Circle(a), Rect(b)) => circle_rect::circle_rect(a, b),
        (Rect(a), Circle(b)) => circle_rect::circle_rect(b, a).map(Contact::flipped),
        (Rect(a), Rect(b)) => rect_rect::rect_rect(a, b),
        (Circle(a), Plane(b)) => circle_plane::circle_plane(a, b),
        (Plane(a), Circle(b)) => circle_plane::circle_plane(b, a).map(Contact::flipped),
        (Rect(a), Plane(b)) => rect_plane::rect_plane(a, b),
        (Plane(a), Rect(b)) => rect_plane::rect_plane(b, a).map(Contact::flipped),
        // Planes never move, so two of them have nothing to resolve.
        (Plane(_), Plane(_)) => None,
    }
}

/// The corners of `corners` that reach furthest against `dir` (smallest dot),
/// averaged: one corner, or the middle of an edge lying flat.
pub(crate) fn deepest(corners: &[Vec2], dir: Vec2) -> Vec2 {
    let lowest = corners.iter().map(|c| c.dot(dir)).fold(f32::INFINITY, f32::min);
    let flat: Vec<Vec2> = corners.iter().copied().filter(|c| c.dot(dir) - lowest < 1e-3).collect();
    flat.iter().copied().sum::<Vec2>() / flat.len() as f32
}
