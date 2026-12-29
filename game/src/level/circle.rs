//! The draggable circle.

use serde::Deserialize;
use tinr_engine::prelude::*;

/// The circle you drag. `grab` is where the mouse holds it (circle position
/// minus mouse position), or None when it is not being dragged.
#[derive(Component, Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Circle {
    #[serde(skip)]
    pub grab: Option<Vec2>,
}

/// System (Decide): the circle follows the mouse while the drag action is held.
pub fn drag(
    actions: Res<ActionState>,
    mut circles: Query<(&mut Circle, &mut Transform, &mut Velocity, &Sprite)>,
) {
    for (mut circle, mut t, mut vel, sprite) in &mut circles {
        if !actions.is_down("drag") {
            circle.grab = None;
            continue;
        }
        if circle.grab.is_none() && t.pos.distance(actions.aim) <= sprite.radius * t.scale {
            circle.grab = Some(t.pos - actions.aim);
        }
        if let Some(offset) = circle.grab {
            t.pos = actions.aim + offset;
            vel.v = Vec2::ZERO;
        }
    }
}
