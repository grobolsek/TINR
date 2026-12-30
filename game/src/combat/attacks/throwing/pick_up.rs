//! Getting a thrown weapon back: where one has to be for that, and taking it.

use tinr_engine::physics::collision::collider::ColliderShape;
use tinr_engine::physics::collision::ray::first_solid;
use tinr_engine::physics::collision::sat::contact;
use tinr_engine::prelude::*;

use super::flight::Thrown;
use crate::characters::animation::is_busy;
use crate::combat::hand::Hand;
use crate::combat::weapon::held_weapon;
use crate::constants::{Constants, ThrowingConstants};
use crate::level::load::FromLevel;

/// From its middle to its tip, at scale 1.
pub(super) fn half_length(world: &World, weapon: Entity) -> f32 {
    match world.get::<Collider>(weapon).map(|c| c.shape) {
        Some(ColliderShape::Rect { half_size }) => half_size.x,
        _ => 0.0,
    }
}

/// Where one reaches for a weapon that is stuck at `place`: just above the
/// ground at its tip. Not its middle, which can be inside a step it leans on.
pub(super) fn goal(world: &World, weapon: Entity, place: &Transform) -> Vec2 {
    let tip = Vec2::from_angle(place.rot) * half_length(world, weapon) * place.scale;
    let above = world.resource::<Constants>().throwing.reach_above;
    place.pos + tip - world.resource::<Gravity>().down_dir() * above
}

/// Whether `body` fits anywhere from where it could reach `goal`. Tries places
/// a `room_step` apart; one it does not try is at most a few pixels bigger than the body.
pub(super) fn has_room(world: &mut World, body: Entity, goal: Vec2) -> bool {
    let Some(shape) = world.get::<Collider>(body).map(|c| c.shape) else { return true };
    let scale = world.get::<GlobalTransform>(body).map_or(1.0, |t| t.scale);
    let mut query = world.query::<(&Collider, &Body, &GlobalTransform)>();
    let solids: Vec<_> = query.iter(world).filter(|(c, b, _)| b.is_static && !c.sensor).collect();
    let ThrowingConstants { arm, room_step, .. } = world.resource::<Constants>().throwing;
    let steps = (arm / room_step) as i32;
    (-steps..=steps).any(|i| {
        (-steps..=steps).any(|j| {
            let at = goal + Vec2::new(i as f32, j as f32) * room_step;
            let placed = shape.place(&GlobalTransform { pos: at, rot: 0.0, scale });
            at.distance(goal) <= arm
                && first_solid(solids.iter().copied(), at, goal).is_none()
                && !solids.iter().any(|(c, _, g)| contact(&placed, &c.shape.place(g)).is_some())
        })
    })
}

/// Whether `taker` is near enough to a landed `weapon`, with no wall in between.
pub(super) fn in_reach(world: &mut World, weapon: Entity, taker: Entity) -> bool {
    let Some(at) = world.get::<Transform>(weapon).copied() else { return false };
    let Some(from) = world.get::<GlobalTransform>(taker).map(|t| t.pos) else { return false };
    let goal = goal(world, weapon, &at);
    let arm = world.resource::<Constants>().throwing.arm;
    let mut solids = world.query::<(&Collider, &Body, &GlobalTransform)>();
    from.distance(goal) <= arm && first_solid(solids.iter(world), from, goal).is_none()
}

/// Whether its hand is free, and not still busy throwing.
pub(super) fn can_take(world: &World, e: Entity) -> bool {
    let busy = world
        .get::<Animator>(e)
        .is_some_and(|animator| is_busy(world.resource::<Animations>(), animator));
    world.get::<Hand>(e).is_some() && held_weapon(world, e).is_none() && !busy
}

/// `weapon` is in the hand again, as it was before the throw.
pub(super) fn pick_up(world: &mut World, holder: Entity, weapon: Entity) {
    let Some(thrown) = world.get::<Thrown>(weapon).cloned() else { return };
    // Its place is now relative to the holder; hold_weapon does the rest.
    let pos = world.get::<Hand>(holder).map_or(Vec2::ZERO, |h| h.pos);
    let at = Transform { pos, rot: 0.0, scale: thrown.held_scale };
    world
        .entity_mut(weapon)
        .remove::<(Thrown, Velocity, FromLevel)>()
        .insert((at, ChildOf(holder)));
    let text = format!("{} picks up {}", label(world, holder), label(world, weapon));
    world.resource_mut::<Log>().info(text);
}
