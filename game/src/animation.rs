//! What characters look like doing what they do: which clip plays, and where
//! that puts the hand.

use tinr_engine::graphics::animation::{Animations, Animator};
use tinr_engine::prelude::*;

use crate::Hand;

/// Clips that play to their end before anything else can: an attack is not cut
/// short by running.
const ACTIONS: [&str; 2] = ["attack", "throw"];

/// Whether it is in the middle of an attack or a throw.
pub fn is_busy(animations: &Animations, animator: &Animator) -> bool {
    ACTIONS.contains(&animator.playing.as_str()) && !animations.finished(animator)
}

/// System (Decide, before animate): an action plays on; otherwise jump in the
/// air, run when it wants to go somewhere, idle.
pub fn choose_clip(
    animations: Res<Animations>,
    mut characters: Query<(&mut Animator, &Intent, &Grounded)>,
) {
    for (mut animator, intent, grounded) in &mut characters {
        if is_busy(&animations, &animator) {
            continue;
        }
        animator.play(if !grounded.on_ground {
            "jump"
        } else if intent.dir.x != 0.0 {
            "run"
        } else {
            "idle"
        });
    }
}

/// System (Decide, after animate, before hold_weapon): the Hand is where the
/// picture has it.
pub fn hand_from_frame(
    animations: Res<Animations>,
    mut characters: Query<(&Animator, &Sprite, &mut Hand)>,
) {
    for (animator, sprite, mut hand) in &mut characters {
        let Some((clip, frame)) = animations.now(animator) else { continue };
        let frame = &clip.frames[frame];
        hand.pos = frame.hand * sprite.size;
        hand.angle = frame.angle.unwrap_or(0.0);
    }
}
