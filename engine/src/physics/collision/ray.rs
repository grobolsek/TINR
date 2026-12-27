//! Rays: where a straight line first enters something solid. For what a contact
//! cannot tell: is a wall in between, is there ground ahead, which side of the
//! wall did something small and fast fly into.

use super::collider::{Body, Collider, WorldShape};
use crate::Vec2;
use crate::scene::transform::GlobalTransform;

/// Where a line from `from` to `to` enters a shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit {
    /// How far along the line: 0 at `from`, 1 at `to`.
    pub at: f32,
    pub point: Vec2,
    /// Out of the surface it enters through (unit length).
    pub normal: Vec2,
}

/// Where the line enters `shape`, or None. A line that starts inside does not enter.
pub fn ray(shape: &WorldShape, from: Vec2, to: Vec2) -> Option<RayHit> {
    let along = to - from;
    let (at, normal) = match shape {
        WorldShape::Circle(c) => {
            // |from + at * along - center| = radius: the smaller solution.
            let start = from - c.center;
            let (a, b) = (along.length_squared(), start.dot(along));
            let root = b * b - a * (start.length_squared() - c.radius * c.radius);
            if a == 0.0 || root < 0.0 {
                return None;
            }
            let at = (-b - root.sqrt()) / a;
            (at, (start + along * at).normalize_or(Vec2::NEG_Y))
        }
        WorldShape::Plane(p) => {
            let into = along.dot(p.normal);
            if into >= 0.0 {
                return None; // along it, or out of it
            }
            ((p.point - from).dot(p.normal) / into, p.normal)
        }
        WorldShape::Rect(r) => {
            // For each edge direction, when the line is between the two edges. It
            // is in the box when it is between both pairs: from the last `enter`
            // to the first `leave`.
            let (mut enter, mut leave) = (f32::NEG_INFINITY, f32::INFINITY);
            let mut normal = Vec2::ZERO;
            for (axis, half) in [(r.axes[0], r.half_size.x), (r.axes[1], r.half_size.y)] {
                let (start, speed) = ((from - r.center).dot(axis), along.dot(axis));
                if speed == 0.0 {
                    if start.abs() > half {
                        return None; // beside it all the way
                    }
                    continue;
                }
                let (near, far) =
                    ((-half * speed.signum() - start) / speed, (half * speed.signum() - start) / speed);
                if near > enter {
                    enter = near;
                    normal = -axis * speed.signum();
                }
                leave = leave.min(far);
            }
            if enter > leave {
                return None;
            }
            (enter, normal)
        }
    };
    (0.0..=1.0).contains(&at).then(|| RayHit { at, point: from + along * at, normal })
}

/// Whether a point is inside a shape; its edge counts. A ray cannot tell: one that
/// starts inside does not enter.
pub fn inside(shape: &WorldShape, point: Vec2) -> bool {
    match shape {
        WorldShape::Circle(c) => point.distance_squared(c.center) <= c.radius * c.radius,
        WorldShape::Plane(p) => (point - p.point).dot(p.normal) <= 0.0,
        WorldShape::Rect(r) => {
            let from = point - r.center;
            from.dot(r.axes[0]).abs() <= r.half_size.x && from.dot(r.axes[1]).abs() <= r.half_size.y
        }
    }
}

/// The first of the `solids` that never move (static, no sensor) on the line.
pub fn first_solid<'a>(
    solids: impl Iterator<Item = (&'a Collider, &'a Body, &'a GlobalTransform)>,
    from: Vec2,
    to: Vec2,
) -> Option<RayHit> {
    solids
        .filter(|(collider, body, _)| body.is_static && !collider.sensor)
        .filter_map(|(collider, _, global)| ray(&collider.shape.place(global), from, to))
        .min_by(|a, b| a.at.total_cmp(&b.at))
}
