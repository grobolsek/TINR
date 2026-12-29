//! A thrown weapon in the air: whom it hurts, what it bounces off, where it sticks.

use tinr_engine::physics::collision::collide::{Contacts, Touching};
use tinr_engine::physics::collision::grounded::GROUND_SLOPE;
use tinr_engine::physics::collision::ray::first_solid;
use tinr_engine::prelude::*;

use super::pick_up::{can_take, goal, half_length, has_room, in_reach, pick_up};
use crate::characters::player::Player;
use crate::combat::health::{Health, damage};
use crate::combat::targeting::wall_between;
use crate::combat::weapon::Weapon;
use crate::level::load::FromLevel;

/// In the air this long (it fell out of the map), it goes back to its thrower. So
/// it does when it lands where the thrower cannot get to it.
const LOST_AFTER: f32 = 5.0;
/// An enemy that cannot get to its weapon has it back after this long, in seconds.
/// The player never does: it has to go there.
const GIVE_UP_AFTER: f32 = 12.0;
/// How fast it turns after it bounced off something, in radians per second.
const TUMBLE: f32 = 12.0;

/// On a weapon that was thrown, until it is picked up. Never in data.
#[derive(Component, Debug, Clone)]
pub struct Thrown {
    pub by: Entity,
    /// Seconds in the air.
    pub air: f32,
    /// Seconds on the ground.
    pub lies: f32,
    /// It has hit something: it only falls now, and hurts nobody.
    pub spent: bool,
    /// It is stuck in the ground and can be picked up.
    pub landed: bool,
    /// Its scale in the hand, to be put back when it is picked up.
    pub(super) held_scale: f32,
}

/// The weapon is no longer the thrower's child, and flies.
pub(super) fn launch(world: &mut World, thrower: Entity, weapon: Entity, velocity: Vec2) {
    let Some(from) = world.get::<GlobalTransform>(thrower).copied() else { return };
    let held_scale = world.get::<Transform>(weapon).map_or(1.0, |t| t.scale);
    if let Some(mut sprite) = world.get_mut::<Sprite>(weapon) {
        sprite.flip_x = false; // from now on it is turned, not mirrored
    }
    // From the thrower's middle, so that it cannot start behind a wall next to it.
    let rot = velocity.to_angle();
    let at = Transform { pos: from.pos, rot, scale: from.scale * held_scale };
    let thrown =
        Thrown { by: thrower, air: 0.0, lies: 0.0, spent: false, landed: false, held_scale };
    world.entity_mut(weapon).remove::<ChildOf>().insert((
        at,
        Velocity { v: velocity },
        thrown,
        FromLevel, // no longer cleared with the thrower, so on its own
    ));
}

/// System (Simulate, after integrate): it points where it flies; after it has
/// hit something it tumbles.
pub fn turn_thrown(time: Res<Time>, mut flying: Query<(&mut Transform, &Velocity, &mut Thrown)>) {
    let dt = time.dt as f32;
    for (mut t, vel, mut thrown) in &mut flying {
        thrown.air += dt;
        if thrown.spent {
            t.rot += TUMBLE * dt;
        } else {
            t.rot = vel.v.to_angle();
        }
    }
}

/// System (Gameplay, after Collide): what happens to every thrown weapon. In the
/// air it hurts who it hits, bounces off walls and ceilings and sticks in the
/// ground (only there: everywhere else it could be out of reach). On the ground its
/// thrower picks it up; if that one is dead, it is gone too.
pub fn thrown_hits(world: &mut World) {
    let mut q = world.query::<(Entity, &Thrown)>();
    let all: Vec<(Entity, Thrown)> = q.iter(world).map(|(e, t)| (e, t.clone())).collect();
    for (weapon, thrown) in all {
        let ownerless = world.get_entity(thrown.by).is_err(); // its thrower is dead
        if ownerless && (thrown.landed || thrown.air > LOST_AFTER) {
            world.despawn(weapon);
        } else if thrown.landed {
            let lies = thrown.lies + world.resource::<Time>().dt as f32;
            if let Some(mut thrown) = world.get_mut::<Thrown>(weapon) {
                thrown.lies = lies;
            }
            let gives_up = lies > GIVE_UP_AFTER && world.get::<Player>(thrown.by).is_none();
            if can_take(world, thrown.by) && (gives_up || in_reach(world, weapon, thrown.by)) {
                pick_up(world, thrown.by, weapon);
            }
        } else if thrown.air > LOST_AFTER {
            if can_take(world, thrown.by) {
                pick_up(world, thrown.by, weapon);
            } // else it is tried again every tick, until the hand is free
        } else {
            if !thrown.spent {
                let touched = touched_by(world, weapon);
                hurt_first(world, weapon, thrown.by, touched);
            }
            hit_solids(world, weapon);
        }
    }
}

/// Everything `e` touches now.
fn touched_by(world: &World, e: Entity) -> Vec<Entity> {
    let touching = &world.resource::<Contacts>().touching;
    let other = |t: &Touching| match e {
        _ if t.a == e => Some(t.b),
        _ if t.b == e => Some(t.a),
        _ => None,
    };
    touching.iter().filter_map(other).collect()
}

/// A flying `weapon` hurts the first of `touched` that it can, and falls down.
fn hurt_first(world: &mut World, weapon: Entity, by: Entity, touched: Vec<Entity>) {
    for target in touched {
        if target == by
            || world.get::<Health>(target).is_none()
            || wall_between(world, weapon, target)
        {
            continue;
        }
        if let Some(v) = world.get::<Velocity>(weapon).map(|v| v.v) {
            bounce(world, weapon, Vec2::new(-0.15 * v.x, -150.0));
        }
        let amount = world.get::<Weapon>(weapon).map_or(0.0, |w| w.damage);
        damage(world, target, weapon, amount);
        return;
    }
}

/// Stops a flying `weapon` at the first solid thing in its way. Not from its
/// contacts: it is so thin that they cannot tell which side it came from.
fn hit_solids(world: &mut World, weapon: Entity) {
    let Some(spent) = world.get::<Thrown>(weapon).map(|t| t.spent) else { return };
    let Some(v) = world.get::<Velocity>(weapon).map(|v| v.v) else { return };
    let Some(at) = world.get::<Transform>(weapon).copied() else { return };
    let half_length = half_length(world, weapon) * at.scale;
    // From where its middle was a tick ago to its tip. While it tumbles the tip
    // is anywhere, so only its middle counts.
    let ahead = if spent { 0.0 } else { half_length };
    let dt = world.resource::<Time>().dt as f32;
    let (from, tip) = (at.pos - v * dt, at.pos + v.normalize_or_zero() * ahead);
    let mut solids = world.query::<(&Collider, &Body, &GlobalTransform)>();
    let Some(hit) = first_solid(solids.iter(world), from, tip) else { return };

    let down = world.resource::<Gravity>().down_dir();
    if hit.normal.dot(-down) >= GROUND_SLOPE {
        // The ground: its tip goes in a bit. If it was tumbling, it is stood up first.
        let rot = if spent { 65f32.to_radians() } else { at.rot };
        let pos = hit.point - Vec2::from_angle(rot) * (half_length - 6.0 * at.scale);
        land(world, weapon, Transform { pos, rot, ..at });
    } else {
        if let Some(mut t) = world.get_mut::<Transform>(weapon) {
            t.pos = hit.point - v.normalize_or_zero() * ahead + hit.normal; // out of the wall
        }
        bounce(world, weapon, v - hit.normal * v.dot(hit.normal) * 1.15);
    }
}

/// It has hit something: it goes on with velocity `v`, tumbling and harmless.
fn bounce(world: &mut World, weapon: Entity, v: Vec2) {
    if let Some(mut vel) = world.get_mut::<Velocity>(weapon) {
        vel.v = v;
    }
    if let Some(mut thrown) = world.get_mut::<Thrown>(weapon) {
        thrown.spent = true;
    }
}

/// It sticks in the ground at `place`, where the thrower can take it. If there is
/// no room for the thrower anywhere near, it counts as lost, and comes back.
fn land(world: &mut World, weapon: Entity, place: Transform) {
    let Some(by) = world.get::<Thrown>(weapon).map(|t| t.by) else { return };
    let goal = goal(world, weapon, &place);
    let room = has_room(world, by, goal);
    if let Some(mut thrown) = world.get_mut::<Thrown>(weapon) {
        if room {
            thrown.landed = true;
        } else {
            thrown.air = f32::INFINITY;
        }
    }
    // Nothing without a Velocity falls.
    world.entity_mut(weapon).insert(place).remove::<Velocity>();
}
