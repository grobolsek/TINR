//! Throwing what you hold. It is the weapon itself that flies, not a copy: the
//! hand is empty until the player goes to where it landed.

use tinr_engine::physics::collision::collide::{Contacts, Touching};
use tinr_engine::physics::collision::collider::ColliderShape;
use tinr_engine::physics::collision::grounded::GROUND_SLOPE;
use tinr_engine::physics::collision::ray::first_solid;
use tinr_engine::physics::collision::sat::contact;
use tinr_engine::prelude::*;

use crate::animation::is_busy;
use crate::combat::{damage, held_weapon, wall_between};
use crate::{Facing, FromLevel, Hand, Health, Player, Weapon};

/// In the air this long (it fell out of the map), it goes back to its thrower. So
/// it does when it lands where the thrower cannot get to it.
const LOST_AFTER: f32 = 5.0;
/// How near its middle the player can pick it up, in pixels. More than touching
/// it: it can land in a gap too low to walk into.
const ARM: f32 = 70.0;
/// How fast it turns after it bounced off something, in radians per second.
const TUMBLE: f32 = 12.0;

/// On a weapon that was thrown, until it is picked up. Never in data.
#[derive(Component, Debug, Clone)]
pub struct Thrown {
    pub by: Entity,
    /// Seconds in the air.
    pub air: f32,
    /// It has hit something: it only falls now, and hurts nobody.
    pub spent: bool,
    /// It is stuck in the ground and can be picked up.
    pub landed: bool,
    /// Its scale in the hand, to be put back when it is picked up.
    held_scale: f32,
}

/// Handler for "Input.throw": play the throw, if it holds something that can be
/// thrown. The weapon leaves the hand in the animation's release_frame.
pub fn start_throw(world: &mut World, ev: &mut GameEvent) {
    let Some(thrower) = ev.target else { return };
    let weapon = held_weapon(world, thrower).and_then(|w| world.get::<Weapon>(w));
    if weapon.is_none_or(|w| w.throw_speed <= 0.0) {
        return;
    }
    let animations = world.resource::<Animations>();
    let Some(animator) = world.get::<Animator>(thrower) else { return };
    if is_busy(animations, animator) || !animator.clips.contains_key("throw") {
        return;
    }
    if let Some(mut animator) = world.get_mut::<Animator>(thrower) {
        animator.restart("throw");
    }
    let to = aim_direction(world, thrower);
    if let Some(mut facing) = world.get_mut::<Facing>(thrower) {
        facing.dir = to.x.signum();
    }
}

/// From its middle to where its Intent aims (the mouse).
fn aim_direction(world: &World, e: Entity) -> Vec2 {
    let at = world.get::<GlobalTransform>(e).map_or(Vec2::ZERO, |t| t.pos);
    let aim = world.get::<Intent>(e).map_or(at, |i| i.aim);
    (aim - at).normalize_or(Vec2::X)
}

/// System (Decide, last): whoever is at the release_frame of a throw lets go.
pub fn release(world: &mut World) {
    let mut throwers = world.query::<(Entity, &Animator)>();
    let ready: Vec<Entity> = {
        let animations = world.resource::<Animations>();
        let lets_go = |a: &Animator| {
            a.playing == "throw"
                && animations.now(a).is_some_and(|(c, f)| f >= c.release_frame.unwrap_or(0))
        };
        throwers.iter(world).filter(|(_, a)| lets_go(a)).map(|(e, _)| e).collect()
    };
    for thrower in ready {
        if let Some(weapon) = held_weapon(world, thrower) {
            launch(world, thrower, weapon);
        }
    }
}

/// The weapon is no longer the thrower's child, and flies.
fn launch(world: &mut World, thrower: Entity, weapon: Entity) {
    let dir = aim_direction(world, thrower);
    let Some(from) = world.get::<GlobalTransform>(thrower).copied() else { return };
    let Some(speed) = world.get::<Weapon>(weapon).map(|w| w.throw_speed) else { return };
    let held_scale = world.get::<Transform>(weapon).map_or(1.0, |t| t.scale);
    if let Some(mut sprite) = world.get_mut::<Sprite>(weapon) {
        sprite.flip_x = false; // from now on it is turned, not mirrored
    }
    // From the thrower's middle, so that it cannot start behind a wall next to it.
    let at = Transform { pos: from.pos, rot: dir.to_angle(), scale: from.scale * held_scale };
    let thrown = Thrown { by: thrower, air: 0.0, spent: false, landed: false, held_scale };
    world.entity_mut(weapon).remove::<ChildOf>().insert((
        at,
        Velocity { v: dir * speed },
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
/// ground (only there: everywhere else it could be out of reach). On the ground
/// the player picks it up.
pub fn thrown_hits(world: &mut World) {
    let mut q = world.query::<(Entity, &Thrown)>();
    let all: Vec<(Entity, Thrown)> = q.iter(world).map(|(e, t)| (e, t.clone())).collect();
    for (weapon, thrown) in all {
        if thrown.landed {
            if let Some(player) = in_reach_of(world, weapon) {
                pick_up(world, player, weapon);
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
        if target == by || world.get::<Health>(target).is_none() || wall_between(world, weapon, target)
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

/// It sticks in the ground at `place`, where the player can take it. If there is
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

/// From its middle to its tip, at scale 1.
fn half_length(world: &World, weapon: Entity) -> f32 {
    match world.get::<Collider>(weapon).map(|c| c.shape) {
        Some(ColliderShape::Rect { half_size }) => half_size.x,
        _ => 0.0,
    }
}

/// Where a player reaches for a weapon that is stuck at `place`: just above the
/// ground at its tip. Not its middle, which can be inside a step it leans on.
fn goal(world: &World, weapon: Entity, place: &Transform) -> Vec2 {
    let tip = Vec2::from_angle(place.rot) * half_length(world, weapon) * place.scale;
    place.pos + tip - world.resource::<Gravity>().down_dir() * 16.0
}

/// Whether `body` fits anywhere from where it could reach `goal`. Tries places
/// 8 px apart; one it does not try is at most a few pixels bigger than the body.
fn has_room(world: &mut World, body: Entity, goal: Vec2) -> bool {
    let Some(shape) = world.get::<Collider>(body).map(|c| c.shape) else { return true };
    let scale = world.get::<GlobalTransform>(body).map_or(1.0, |t| t.scale);
    let mut query = world.query::<(&Collider, &Body, &GlobalTransform)>();
    let solids: Vec<_> =
        query.iter(world).filter(|(c, b, _)| b.is_static && !c.sensor).collect();
    let steps = (ARM / 8.0) as i32;
    (-steps..=steps).any(|i| {
        (-steps..=steps).any(|j| {
            let at = goal + Vec2::new(i as f32, j as f32) * 8.0;
            let placed = shape.place(&GlobalTransform { pos: at, rot: 0.0, scale });
            at.distance(goal) <= ARM
                && first_solid(solids.iter().copied(), at, goal).is_none()
                && !solids.iter().any(|(c, _, g)| contact(&placed, &c.shape.place(g)).is_some())
        })
    })
}

/// A player that can pick up a landed `weapon`: near enough, no wall in between.
fn in_reach_of(world: &mut World, weapon: Entity) -> Option<Entity> {
    let at = *world.get::<Transform>(weapon)?;
    let goal = goal(world, weapon, &at);
    let mut players = world.query_filtered::<(Entity, &GlobalTransform), With<Player>>();
    let near: Vec<(Entity, Vec2)> = players.iter(world).map(|(e, t)| (e, t.pos)).collect();
    let mut solids = world.query::<(&Collider, &Body, &GlobalTransform)>();
    near.into_iter()
        .filter(|(_, from)| from.distance(goal) <= ARM)
        .filter(|(_, from)| first_solid(solids.iter(world), *from, goal).is_none())
        .map(|(e, _)| e)
        .find(|e| can_take(world, *e))
}

/// The player, with a hand that is free and not still busy throwing.
fn can_take(world: &World, e: Entity) -> bool {
    let busy = world
        .get::<Animator>(e)
        .is_some_and(|animator| is_busy(world.resource::<Animations>(), animator));
    world.get::<Player>(e).is_some()
        && world.get::<Hand>(e).is_some()
        && held_weapon(world, e).is_none()
        && !busy
}

/// `weapon` is in the hand again, as it was before the throw.
fn pick_up(world: &mut World, holder: Entity, weapon: Entity) {
    let Some(thrown) = world.get::<Thrown>(weapon).cloned() else { return };
    // Its place is now relative to the holder; hold_weapon does the rest.
    let pos = world.get::<Hand>(holder).map_or(Vec2::ZERO, |h| h.pos);
    let at = Transform { pos, rot: 0.0, scale: thrown.held_scale };
    world.entity_mut(weapon).remove::<(Thrown, Velocity, FromLevel)>().insert((at, ChildOf(holder)));
    let text = format!("{} picks up {}", label(world, holder), label(world, weapon));
    world.resource_mut::<Log>().info(text);
}
