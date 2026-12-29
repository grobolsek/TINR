//! Which way a character looks.

use serde::Deserialize;
use tinr_engine::prelude::*;

use super::animation::is_busy;

/// Which way something looks: below 0 is left; 0 (the default) and above is
/// right. `Facing: {}` in data, or `Facing: {dir: -1}` to start looking left.
#[derive(Component, Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Facing {
    pub dir: f32,
}

/// System (Decide, before animate): anything with an Intent looks the way it last wanted
/// to go. Not in an attack or a throw: that goes on the way it began.
pub fn turn_to_intent(
    animations: Res<Animations>,
    mut lookers: Query<(&Intent, &mut Facing, Option<&Animator>)>,
) {
    for (intent, mut facing, animator) in &mut lookers {
        let busy = animator.is_some_and(|a| is_busy(&animations, a));
        if intent.dir.x != 0.0 && !busy {
            facing.dir = intent.dir.x.signum(); // no input keeps the last direction
        }
    }
}

/// System (Decide, after turn_to_intent): a picture looks the way its entity faces.
pub fn face_sprite(mut q: Query<(&Facing, &mut Sprite)>) {
    for (facing, mut sprite) in &mut q {
        sprite.flip_x = facing.dir < 0.0;
    }
}
