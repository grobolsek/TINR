//! Box against box: four axes, the two edge directions of each box.

use super::{Contact, deepest, smallest_overlap};
use crate::physics::collision::collider::{WorldRect, WorldShape};

pub fn rect_rect(a: &WorldRect, b: &WorldRect) -> Option<Contact> {
    let axes = [a.axes[0], a.axes[1], b.axes[0], b.axes[1]];
    let (normal, depth) = smallest_overlap(&WorldShape::Rect(*a), &WorldShape::Rect(*b), &axes)?;
    // Approximate: the corner (or flat edge) of b that sits deepest inside a.
    Some(Contact { normal, depth, point: deepest(&b.corners(), normal) })
}
