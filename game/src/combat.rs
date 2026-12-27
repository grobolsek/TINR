//! Who hurts whom: attacks, what blocks them, and what damage does.

use tinr_engine::physics::collision::collide::Contacts;
use tinr_engine::physics::collision::collider::{WorldRect, WorldShape};
use tinr_engine::physics::collision::sat::contact;
use tinr_engine::prelude::*;

use crate::animation::is_busy;
use crate::{Health, Weapon};

/// Handler for "Input.attack".
pub fn start_attack(world: &mut World, ev: &mut GameEvent) {
    if let Some(attacker) = ev.target {
        attack(world, attacker);
    }
}

/// `attacker` plays its attack, if it holds a weapon and is not already in an
/// attack or a throw. The animation does the rest: it moves the hand, and in
/// its hit_frames the weapon hurts.
pub fn attack(world: &mut World, attacker: Entity) {
    let Some(weapon) = held_weapon(world, attacker) else { return };
    let animations = world.resource::<Animations>();
    let Some(animator) = world.get::<Animator>(attacker) else { return };
    if is_busy(animations, animator) || !animator.clips.contains_key("attack") {
        return;
    }
    if let Some(mut animator) = world.get_mut::<Animator>(attacker) {
        animator.restart("attack");
    }
    if let Some(mut w) = world.get_mut::<Weapon>(weapon) {
        w.hurt.clear(); // a new attack can hurt everyone again
    }
}

/// The weapon in its hand: its first child that is one.
pub fn held_weapon(world: &World, holder: Entity) -> Option<Entity> {
    world.get::<Children>(holder)?.iter().find(|c| world.get::<Weapon>(*c).is_some())
}

/// Whether `holder` is attacking and at a frame that hurts.
fn is_hitting(world: &World, holder: Entity) -> bool {
    let Some(animator) = world.get::<Animator>(holder) else { return false };
    let now = world.resource::<Animations>().now(animator);
    animator.playing == "attack"
        && now.is_some_and(|(clip, frame)| clip.hit_frames.contains(&frame))
}

/// Takes `amount` off the Health of `target`, and logs that `by` did it. At 0 hp
/// it fires "Killed" on the target and despawns it, with its children. All
/// damage goes through here. Something without Health is not hurt.
pub fn damage(world: &mut World, target: Entity, by: Entity, amount: f32) {
    let Some(mut health) = world.get_mut::<Health>(target) else { return };
    health.hp -= amount;
    let (hp, dead) = (health.hp, health.hp <= 0.0);
    let text = format!("{} hits {}: {hp} hp left", label(world, by), label(world, target));
    world.resource_mut::<Log>().info(text);
    if dead {
        // Before the despawn, so handlers can still look at what was killed.
        fire(world, GameEvent::new("Killed").on(target).with("by", by));
        world.despawn(target); // its children (its spear) go with it
    }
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

/// `weapon` hurts `target`, if it is a weapon, its holder is at a frame of
/// its attack that hurts, it has not hurt it in this attack yet, and no wall is between its holder and the target.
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

/// Whether something solid that never moves is on the straight line between the
/// middles of `a` and `b`.
pub fn wall_between(world: &mut World, a: Entity, b: Entity) -> bool {
    let middle = |e: Entity| world.get::<GlobalTransform>(e).map(|t| t.pos);
    let (Some(from), Some(to)) = (middle(a), middle(b)) else { return false };
    let Some(along) = (to - from).try_normalize() else { return false }; // the same place
    // The line as a box 1 unit thick, so the collision tests can be used on it.
    let line = WorldShape::Rect(WorldRect {
        center: (from + to) / 2.0,
        half_size: Vec2::new(from.distance(to) / 2.0, 0.5),
        axes: [along, along.perp()],
    });
    let mut solids = world.query::<(&Collider, &Body, &GlobalTransform)>();
    solids.iter(world).any(|(collider, body, at)| {
        body.is_static && !collider.sensor && contact(&line, &collider.shape.place(at)).is_some()
    })
}
