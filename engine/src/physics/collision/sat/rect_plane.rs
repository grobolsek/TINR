//! Box against plane: the axis is the plane's normal; the deepest corner is
//! where they touch.

use super::{Contact, SLOP, deepest};
use crate::physics::collision::collider::{WorldPlane, WorldRect};

pub fn rect_plane(rect: &WorldRect, plane: &WorldPlane) -> Option<Contact> {
    let n = plane.normal;
    // How far the box reaches towards the plane, measured along its normal.
    let [ax, ay] = rect.axes;
    let reach = rect.half_size.x * ax.dot(n).abs() + rect.half_size.y * ay.dot(n).abs();
    let dist = (rect.center - plane.point).dot(n);
    let depth = reach - dist;
    if depth <= -SLOP {
        return None;
    }
    Some(Contact { normal: -n, depth, point: deepest(&rect.corners(), n) })
}
