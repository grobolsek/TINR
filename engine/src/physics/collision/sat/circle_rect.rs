//! Circle against box: three axes, the box's two edge directions and the line
//! from the circle's centre to the box's nearest corner. Without the third, a
//! circle just off a corner would count as touching.

use super::{Contact, smallest_overlap};
use crate::Vec2;
use crate::physics::collision::collider::{WorldCircle, WorldRect, WorldShape};

pub fn circle_rect(circle: &WorldCircle, rect: &WorldRect) -> Option<Contact> {
    let corner_axis = nearest_corner(rect, circle.center) - circle.center;
    let axes = [rect.axes[0], rect.axes[1], corner_axis];
    let (a, b) = (WorldShape::Circle(*circle), WorldShape::Rect(*rect));
    let (normal, depth) = smallest_overlap(&a, &b, &axes)?;
    Some(Contact { normal, depth, point: circle.center + normal * circle.radius })
}

/// The corner of `rect` nearest to `point` (the first one on a tie).
fn nearest_corner(rect: &WorldRect, point: Vec2) -> Vec2 {
    let corners = rect.corners();
    let mut best = corners[0];
    for c in &corners[1..] {
        if c.distance_squared(point) < best.distance_squared(point) {
            best = *c;
        }
    }
    best
}
