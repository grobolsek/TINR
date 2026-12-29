//! Hands: where they are, and holding a weapon in one.

use serde::Deserialize;
use tinr_engine::prelude::*;

use super::weapon::Weapon;
use crate::characters::facing::Facing;

/// Where a character holds things: on the holder (the player, later enemies),
/// for a holder facing right. Its children with a Weapon are held here; the
/// holder also needs a Facing. With an Animator the animation sets it, so data
/// only says `Hand: {}`.
#[derive(Component, Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Hand {
    /// Where the hand is, relative to the holder's center, in pixels.
    pub pos: Vec2,
    /// Degrees; 0 points what it holds to the right, negative turns it up.
    pub angle: f32,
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

/// System (Decide, after turn_to_intent): every weapon is held in its parent's
/// Hand, turned by the hand's angle around it, and mirrored when the holder
/// faces left. The entity sits at the weapon's middle, so a centred Collider and
/// the Sprite line up; the Sprite's offset turns and mirrors with it.
pub fn hold_weapon(
    holders: Query<(&Hand, &Facing)>,
    mut weapons: Query<(&Weapon, &ChildOf, &mut Transform, &mut Sprite)>,
) {
    for (weapon, child_of, mut t, mut sprite) in &mut weapons {
        let Ok((hand, facing)) = holders.get(child_of.parent()) else { continue };
        let side = if facing.dir < 0.0 { -1.0 } else { 1.0 };
        let angle = hand.angle.to_radians();
        // The weapon's middle, facing right: `center` turned by the angle, from the hand.
        let held = hand.pos + Vec2::from_angle(angle).rotate(weapon.center);
        t.pos = Vec2::new(held.x * side, held.y); // facing left mirrors it
        t.rot = angle * side; // and turns the other way
        sprite.flip_x = side < 0.0;
    }
}
