//! The throw itself, from the button until the weapon leaves the hand.

use serde::Deserialize;
use tinr_engine::physics::collision::ray::first_solid;
use tinr_engine::prelude::*;

use super::aiming::{Throw, target};
use super::flight::launch;
use crate::characters::animation::is_busy;
use crate::characters::facing::Facing;
use crate::characters::player::Player;
use crate::combat::targeting::aim_direction;
use crate::combat::weapon::{Weapon, held_weapon};
use crate::constants::Constants;

/// An enemy that throws its weapon instead of striking with it, at where the player
/// will be, and then goes to get it back. In data: `Thrower: {}`; the weapon needs a
/// `throw_speed`.
#[derive(Component, Debug, Clone, Default, Deserialize)]
pub struct Thrower;

/// Handler for "Input.throw".
pub fn start_throw(world: &mut World, ev: &mut GameEvent) {
    if let Some(thrower) = ev.target {
        throw(world, thrower);
    }
}

/// `thrower` plays its throw, if it holds something that can be thrown and there is a
/// throw that gets there. The weapon leaves the hand in the animation's release_frame.
pub fn throw(world: &mut World, thrower: Entity) {
    let Some(weapon) = held_weapon(world, thrower) else { return };
    if world.get::<Weapon>(weapon).is_none_or(|w| w.throw_speed <= 0.0) {
        return;
    }
    let animations = world.resource::<Animations>();
    let Some(animator) = world.get::<Animator>(thrower) else { return };
    if is_busy(animations, animator) || !animator.clips.contains_key("throw") {
        return;
    }
    let Some(velocity) = throw_velocity(world, thrower, weapon) else { return };
    if let Some(mut animator) = world.get_mut::<Animator>(thrower) {
        animator.restart("throw");
    }
    if let Some(mut facing) = world.get_mut::<Facing>(thrower) {
        facing.dir = velocity.x.signum();
    }
}

/// How fast and which way the weapon leaves the hand. None for an enemy that cannot
/// get the player with any throw: only the player has a mouse to aim with instead.
fn throw_velocity(world: &mut World, thrower: Entity, weapon: Entity) -> Option<Vec2> {
    if world.get::<Thrower>(thrower).is_some() {
        return throw_at_player(world, thrower, weapon).map(|throw| throw.velocity);
    }
    let strength = world.get::<Weapon>(weapon)?.throw_speed;
    Some(aim_direction(world, thrower) * strength)
}

/// The throw that meets the player if it goes on like now; None without a player, or
/// if it is too far.
fn throw_at_player(world: &mut World, thrower: Entity, weapon: Entity) -> Option<Throw> {
    let constants = *world.resource::<Constants>();
    let mut players = world.query_filtered::<(&GlobalTransform, &Velocity), With<Player>>();
    let (at, velocity) = players.iter(world).next().map(|(t, v)| (t.pos, v.v))?;
    let mut solids = world.query::<(&Collider, &Body, &GlobalTransform)>();
    let look = |from: Vec2, to: Vec2| first_solid(solids.iter(world), from, to).map(|h| h.point);
    let target = target(at, velocity, &constants, look);
    let from = world.get::<GlobalTransform>(thrower)?.pos;
    let strength = world.get::<Weapon>(weapon)?.throw_speed;
    let scale = world.get::<Body>(weapon).map_or(0.0, |b| b.gravity_scale);
    let pull = constants.world.gravity * scale;
    let dt = world.resource::<Time>().fixed_dt as f32;
    Throw::at(&target, from, strength, pull, dt, constants.throwing.longest_throw)
}

/// System (Decide, last): whoever is at the release_frame of a throw lets go. If the
/// player got away since the throw began, an enemy stops it and keeps its weapon.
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
        let Some(weapon) = held_weapon(world, thrower) else { continue };
        if let Some(velocity) = throw_velocity(world, thrower, weapon) {
            launch(world, thrower, weapon, velocity);
        } else if let Some(mut animator) = world.get_mut::<Animator>(thrower) {
            animator.play("idle"); // or it would let go in a later frame of the throw
        }
    }
}
