//! Striking with what is in the hand: a thrust of the spear, a cut of the sword.

use tinr_engine::physics::collision::collide::Contacts;
use tinr_engine::prelude::*;

use crate::characters::animation::is_busy;
use crate::characters::facing::Facing;
use crate::combat::health::{Health, damage};
use crate::combat::targeting::{aim_direction, wall_between};
use crate::combat::weapon::{Weapon, held_weapon};

/// Handler for "Input.attack": attacks towards the mouse. Only the player gets here; an
/// enemy looks at the player already.
pub fn start_attack(world: &mut World, ev: &mut GameEvent) {
    if let Some(attacker) = ev.target {
        if !attack(world, attacker) {
            return; // a press during an attack does not turn it
        }
        let dir = aim_direction(world, attacker).x.signum();
        if let Some(mut facing) = world.get_mut::<Facing>(attacker) {
            facing.dir = dir;
        }
    }
}

/// `attacker` plays its attack, if it holds a weapon and is not already in an
/// attack or a throw. The animation does the rest: it moves the hand, and in
/// its hit_frames the weapon hurts. Whether the attack began.
pub fn attack(world: &mut World, attacker: Entity) -> bool {
    let Some(weapon) = held_weapon(world, attacker) else { return false };
    let animations = world.resource::<Animations>();
    let Some(animator) = world.get::<Animator>(attacker) else { return false };
    if is_busy(animations, animator) || !animator.clips.contains_key("attack") {
        return false;
    }
    if let Some(mut animator) = world.get_mut::<Animator>(attacker) {
        animator.restart("attack");
    }
    if let Some(mut w) = world.get_mut::<Weapon>(weapon) {
        w.hurt.clear(); // a new attack can hurt everyone again
    }
    true
}

/// Whether `holder` is attacking and at a frame that hurts.
fn is_hitting(world: &World, holder: Entity) -> bool {
    let Some(animator) = world.get::<Animator>(holder) else { return false };
    let now = world.resource::<Animations>().now(animator);
    animator.playing == "attack"
        && now.is_some_and(|(clip, frame)| clip.hit_frames.contains(&frame))
}

/// System (Gameplay, after Collide): every weapon in an attack hurts what it
/// touches now. It looks at the contacts there are, not at "Hit" events: those come only
/// when a contact begins, so they miss what the weapon was already inside of.
pub fn weapon_hits(world: &mut World) {
    let touching: Vec<(Entity, Entity)> =
        world.resource::<Contacts>().touching.iter().map(|t| (t.a, t.b)).collect();
    for (a, b) in touching {
        strike(world, a, b); // either of the two can be the weapon
        strike(world, b, a);
    }
}

/// `weapon` hurts `target`, if it is a weapon, its holder is at a frame of its attack
/// that hurts, it has not hurt it in this attack yet, and no wall is between its holder
/// and the target.
fn strike(world: &mut World, weapon: Entity, target: Entity) {
    let Some(w) = world.get::<Weapon>(weapon) else { return };
    if w.hurt.contains(&target) || world.get::<Health>(target).is_none() {
        return;
    }
    let amount = w.damage;
    let Some(holder) = world.get::<ChildOf>(weapon).map(|c| c.parent()) else { return };
    if !is_hitting(world, holder) || wall_between(world, holder, target) {
        return; // not in `hurt`: a later frame of the attack can still hurt
    }
    if let Some(mut w) = world.get_mut::<Weapon>(weapon) {
        w.hurt.push(target);
    }
    damage(world, target, weapon, amount);
}
