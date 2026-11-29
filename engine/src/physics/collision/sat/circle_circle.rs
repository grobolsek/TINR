//! Circle against circle: the axis is the line between the centres.

use super::{Contact, SLOP};
use crate::Vec2;
use crate::physics::collision::collider::WorldCircle;

pub fn circle_circle(a: &WorldCircle, b: &WorldCircle) -> Option<Contact> {
    let d = b.center - a.center;
    let dist = d.length();
    let depth = a.radius + b.radius - dist;
    if depth <= -SLOP {
        return None;
    }
    // Same centre: any direction works; a fixed one keeps runs identical.
    let normal = if dist > 1e-6 { d / dist } else { Vec2::X };
    Some(Contact { normal, depth, point: a.center + normal * a.radius })
}
