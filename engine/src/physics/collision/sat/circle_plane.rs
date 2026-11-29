//! Circle against plane: the axis is the plane's normal.

use super::{Contact, SLOP};
use crate::physics::collision::collider::{WorldCircle, WorldPlane};

pub fn circle_plane(circle: &WorldCircle, plane: &WorldPlane) -> Option<Contact> {
    // How far the centre is in front of the plane (negative: behind it).
    let dist = (circle.center - plane.point).dot(plane.normal);
    let depth = circle.radius - dist;
    if depth <= -SLOP {
        return None;
    }
    Some(Contact {
        normal: -plane.normal, // from the circle into the plane
        depth,
        point: circle.center - plane.normal * circle.radius,
    })
}
