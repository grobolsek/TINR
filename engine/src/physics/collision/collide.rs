//! The collide system: detect touching pairs, resolve them, report Hit and HitEnd.

use std::collections::HashSet;

use bevy_ecs::prelude::*;

use super::broad_phase::BroadPhase;
use super::collider::{Body, Collider};
use super::sat::{Contact, contact};
use crate::Vec2;
use crate::events::bus::{GameEvent, fire};
use crate::scene::relations::Instigator;
use crate::scene::transform::{GlobalTransform, Transform, Velocity};

/// What touched in the last collide pass, the lower Seq first. Read it for
/// facts about *now* (standing on something); Hit and HitEnd only say when a
/// contact began or ended.
#[derive(Resource, Default)]
pub struct Contacts {
    pub touching: Vec<Touching>,
}

/// Two colliders touching: `contact.normal` points from `a` to `b`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Touching {
    pub a: Entity,
    pub b: Entity,
    pub contact: Contact,
}

/// System (Collide): find, resolve and report contacts. Exclusive, because the
/// Hit handlers need the whole World. Every pair is found first, then all are
/// resolved, then all are reported: a handler that despawns something cannot
/// pull it out from under the loop.
pub fn collide(world: &mut World) {
    let touches = detect(world);
    for touch in &touches {
        resolve(world, touch);
    }
    report(world, &touches);
}

/// Every pair from the broad phase that really touches (separating axis test).
fn detect(world: &mut World) -> Vec<Touching> {
    let pairs = world.resource::<BroadPhase>().pairs();
    let mut touches = Vec::new();
    for (a, b) in pairs {
        if ignored(world, a, b) {
            continue;
        }
        let (Some(ca), Some(cb)) = (world.get::<Collider>(a), world.get::<Collider>(b)) else {
            continue;
        };
        if !ca.touches(cb) {
            continue;
        }
        let (Some(ga), Some(gb)) =
            (world.get::<GlobalTransform>(a), world.get::<GlobalTransform>(b))
        else {
            continue;
        };
        if let Some(contact) = contact(&ca.shape.place(ga), &cb.shape.place(gb)) {
            touches.push(Touching { a, b, contact });
        }
    }
    touches
}

/// Pairs that never collide: two things that never move (most of a big level),
/// parts of one object (same ChildOf root), and a projectile with whoever fired it
/// (its Instigator).
fn ignored(world: &World, a: Entity, b: Entity) -> bool {
    let fixed = |e: Entity| world.get::<Body>(e).is_some_and(|body| body.is_static);
    if fixed(a) && fixed(b) {
        return true;
    }
    let (ra, rb) = (root(world, a), root(world, b));
    let fired_by = |x: Entity, y: Entity| world.get::<Instigator>(x).is_some_and(|i| i.0 == y);
    ra == rb || fired_by(ra, rb) || fired_by(rb, ra)
}

/// The top of an entity's ChildOf chain.
fn root(world: &World, mut e: Entity) -> Entity {
    // ChildOf has no loops (RelationsPlugin removes them); the cap is a guard.
    for _ in 0..1000 {
        match world.get::<ChildOf>(e) {
            Some(child_of) => e = child_of.parent(),
            None => break,
        }
    }
    e
}

/// How easily `e` is pushed: 1 / mass, or 0 if it never moves (no Body, a
/// static Body, or a child, which moves with its parent instead).
fn inverse_mass(world: &World, e: Entity) -> f32 {
    match world.get::<Body>(e) {
        Some(body) if world.get::<ChildOf>(e).is_none() => body.inverse_mass(),
        _ => 0.0,
    }
}

/// Pushes bodies out of each other (split by mass, all of it onto the one that
/// can move), then bounces them. Sensors and colliders without a Body are skipped.
fn resolve(world: &mut World, touch: &Touching) {
    let sensor = |e: Entity| world.get::<Collider>(e).is_none_or(|c| c.sensor);
    let has_body = |e: Entity| world.get::<Body>(e).is_some();
    if sensor(touch.a) || sensor(touch.b) || !has_body(touch.a) || !has_body(touch.b) {
        return;
    }
    let (wa, wb) = (inverse_mass(world, touch.a), inverse_mass(world, touch.b));
    let total = wa + wb;
    if total == 0.0 {
        return; // neither can move
    }
    let Contact { normal, depth, .. } = touch.contact;
    // Resting within SLOP is touching, but there is nothing to push out.
    let depth = depth.max(0.0);
    push(world, touch.a, -normal * depth * wa / total);
    push(world, touch.b, normal * depth * wb / total);
    bounce(world, touch);
}

/// Moves `e` by `offset`. Only roots are pushed, so their Transform is in world space.
fn push(world: &mut World, e: Entity, offset: Vec2) {
    if offset == Vec2::ZERO {
        return;
    }
    if let Some(mut t) = world.get_mut::<Transform>(e) {
        t.pos += offset;
    }
}

/// Changes the velocities along the contact normal, using mass and restitution:
/// restitution 0 takes away the speed into each other (they slide along), 1
/// sends it back (they bounce). Speed along the surface is kept.
fn bounce(world: &mut World, touch: &Touching) {
    let (a, b, n) = (touch.a, touch.b, touch.contact.normal);
    let velocity = |e: Entity| world.get::<Velocity>(e).map_or(Vec2::ZERO, |v| v.v);
    // How fast a closes in on b along the normal; nothing to do if they separate.
    let closing = (velocity(a) - velocity(b)).dot(n);
    if closing <= 0.0 {
        return;
    }
    let restitution = |e: Entity| world.get::<Body>(e).map_or(0.0, |body| body.restitution);
    let bounciness = restitution(a).max(restitution(b));
    let (wa, wb) = (inverse_mass(world, a), inverse_mass(world, b));
    let impulse = (1.0 + bounciness) * closing / (wa + wb);
    if let Some(mut v) = world.get_mut::<Velocity>(a) {
        v.v -= n * impulse * wa;
    }
    if let Some(mut v) = world.get_mut::<Velocity>(b) {
        v.v += n * impulse * wb;
    }
}

/// Fires Hit on both entities for every contact that is new since the last tick,
/// and HitEnd for every contact that ended; then remembers this tick's pairs.
fn report(world: &mut World, touches: &[Touching]) {
    let previous = std::mem::take(&mut world.resource_mut::<Contacts>().touching);
    let before: HashSet<(Entity, Entity)> = previous.iter().map(|t| (t.a, t.b)).collect();
    let now: HashSet<(Entity, Entity)> = touches.iter().map(|t| (t.a, t.b)).collect();
    let ended: Vec<(Entity, Entity)> =
        previous.iter().map(|t| (t.a, t.b)).filter(|pair| !now.contains(pair)).collect();
    world.resource_mut::<Contacts>().touching = touches.to_vec();

    for t in touches.iter().filter(|t| !before.contains(&(t.a, t.b))) {
        hit(world, t.a, t.b, t.contact.normal);
        hit(world, t.b, t.a, -t.contact.normal);
    }
    for (a, b) in ended {
        hit_end(world, a, b);
        hit_end(world, b, a);
    }
}

/// "Hit" on `e`, with the other entity and the normal pointing away from `e`.
/// Skipped if a handler of an earlier Hit despawned either of them.
fn hit(world: &mut World, e: Entity, other: Entity, normal: Vec2) {
    if world.get_entity(e).is_ok() && world.get_entity(other).is_ok() {
        fire(world, GameEvent::new("Hit").on(e).with("other", other).with("normal", normal));
    }
}

/// "HitEnd" on `e`, with the other entity (which may be gone by now).
fn hit_end(world: &mut World, e: Entity, other: Entity) {
    if world.get_entity(e).is_ok() {
        fire(world, GameEvent::new("HitEnd").on(e).with("other", other));
    }
}
