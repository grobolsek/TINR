//! What every enemy does in a tick: finish what it began, look for the player, attack
//! or go there.

use tinr_engine::bevy_ecs::query::QueryData;
use tinr_engine::prelude::*;

use super::brain::{Brain, Mode};
use super::eyes::{Eyes, Solid};
use super::pathfinding::follow::Pathfinder;
use crate::characters::facing::Facing;
use crate::characters::player::Player;
use crate::characters::runner::Runner;
use crate::combat::attacks::melee::attack;
use crate::combat::attacks::throwing::aiming::{Throw, target};
use crate::combat::attacks::throwing::flight::Thrown;
use crate::combat::attacks::throwing::throw::{Thrower, throw};
use crate::combat::weapon::Weapon;
use crate::constants::Constants;

/// What it takes to think: what an enemy decides about, and what it senses.
#[derive(QueryData)]
#[query_data(mutable)]
pub struct Thinker {
    me: Entity,
    pub(super) brain: &'static mut Brain,
    pub(super) intent: &'static mut Intent,
    facing: &'static mut Facing,
    pub(super) runner: &'static mut Runner,
    finder: Option<&'static mut Pathfinder>,
    throws: Has<Thrower>,
    pub(super) grounded: &'static Grounded,
    collider: &'static Collider,
    at: &'static GlobalTransform,
}

/// System (Decide, before anything reads the Intent).
#[allow(clippy::too_many_arguments)] // it senses a lot
pub fn think(
    time: Res<Time>,
    constants: Res<Constants>,
    players: Query<(&GlobalTransform, &Grounded, &Velocity), With<Player>>,
    solids: Query<Solid>,
    held: Query<(&Weapon, &Body, &ChildOf)>,
    thrown: Query<(&Thrown, &Collider, &GlobalTransform)>,
    mut enemies: Query<Thinker>,
    mut commands: Commands,
) {
    let dt = time.dt as f32;
    let around = Vec2::splat(constants.ai.look_around);
    let player = players.iter().next().map(|(t, g, v)| (t.pos, g.on_ground, v.v));

    for mut enemy in &mut enemies {
        let (me, at, on_ground) = (enemy.me, enemy.at.pos, enemy.grounded.on_ground);
        let half = enemy.collider.half_size(enemy.at.scale);
        enemy.intent.dir = Vec2::ZERO; // stands, unless it decides to go somewhere below
        enemy.brain.timer = (enemy.brain.timer - dt).max(0.0);

        // 1. Something started is finished, wherever the player is now.
        match enemy.brain.mode {
            Mode::WindUp if enemy.brain.timer == 0.0 => {
                let throws = enemy.throws;
                commands.queue(move |world: &mut World| {
                    if throws {
                        throw(world, me);
                    } else {
                        attack(world, me);
                    }
                });
                enemy.brain.mode = Mode::Rest;
                enemy.brain.timer = enemy.brain.rest;
                continue;
            }
            Mode::WindUp | Mode::Rest if enemy.brain.timer > 0.0 => continue,
            Mode::Jump if !on_ground => {
                // Towards its spot, slower when it is nearly above it.
                enemy.intent.dir.x = ((enemy.brain.land_x - at.x) / half.x).clamp(-1.0, 1.0);
                continue;
            }
            _ if enemy.finder.is_some() && !on_ground => continue, // follow_ways steers it
            _ => {}
        }
        let old_goal = enemy.finder.as_mut().and_then(|finder| finder.goal.take());

        // 2. Whoever has thrown its weapon gets it back, before anything else.
        let weapon = held.iter().find(|(_, _, child_of)| child_of.parent() == me);
        if enemy.throws && weapon.is_none() {
            enemy.brain.mode = Mode::Fetch;
            let mine = thrown.iter().find(|(thrown, _, _)| thrown.by == me && thrown.landed);
            if let Some((_, collider, lies)) = mine {
                // Its tip is in the ground.
                let along = Vec2::from_angle(lies.rot) * collider.half_size(lies.scale).x;
                let eyes = Eyes::new(at, half, around, &constants, solids.iter());
                enemy.go_to(&eyes, lies.pos + along - Vec2::new(0.0, half.y), true);
            }
            continue;
        }

        // 3. Does it know where the player is? It sees it (near enough and no wall in
        // between), or it has seen it a moment ago.
        let near = player.is_some_and(|(p, ..)| (p - at).abs().cmple(enemy.brain.sight).all());
        let knows = near || enemy.brain.remembers > 0.0;
        let Some((player, player_stands, velocity)) = player.filter(|_| knows) else {
            enemy.brain.give_up();
            continue;
        };
        let reach = enemy.brain.sight.max(around);
        let eyes = Eyes::new(at, half, reach, &constants, solids.iter());
        let sees = near && eyes.look(at, player).is_none();
        enemy.brain.remembers =
            if sees { enemy.brain.memory } else { (enemy.brain.remembers - dt).max(0.0) };
        if !sees && enemy.brain.remembers == 0.0 {
            enemy.brain.give_up();
            continue;
        }

        let to = player - at;
        let on_its_head =
            to.x.abs() < 2.0 * half.x && (to.y - 2.0 * half.y).abs() < constants.ai.same_height;
        if on_its_head && on_ground {
            // Nothing to hit there. Down again, the way it looks, if there is no wall.
            if eyes.wall_ahead(enemy.facing.dir) {
                enemy.facing.dir *= -1.0;
            }
            enemy.intent.dir.x = enemy.facing.dir;
            continue;
        }

        // 4. Close enough: attack.
        enemy.facing.dir = to.x.signum();
        let can_hit = match weapon.filter(|_| enemy.throws) {
            // A throw: if there is one that gets there, with nothing in its way.
            Some((weapon, body, _)) => {
                let look = |a, b| eyes.look(a, b).map(|hit| hit.point);
                let target = target(player, velocity, &constants, look);
                let pull = constants.world.gravity * body.gravity_scale;
                let numbers = &constants.throwing;
                Throw::at(&target, at, weapon.throw_speed, pull, dt, numbers.longest_throw)
                    .is_some_and(|throw| eyes.are_free(&throw.path(numbers.path_step)))
            }
            // A strike does not reach a player who stands on something higher or lower;
            // one in the air comes down again.
            None => !player_stands || to.y.abs() < half.y,
        };
        if sees && can_hit && to.x.abs() <= enemy.brain.attack_range {
            enemy.brain.mode = Mode::WindUp;
            enemy.brain.timer = enemy.brain.wind_up;
            continue;
        }

        // 5. Go there. A way is planned to where the player stands, or stood before it
        // jumped.
        enemy.brain.mode = Mode::Chase;
        let place = match old_goal {
            Some(old) if !player_stands => old,
            _ => player,
        };
        enemy.go_to(&eyes, place, player_stands);
    }
}

impl ThinkerItem<'_, '_> {
    /// Takes a step towards `place` (where a body's middle is): along a planned way
    /// with a Pathfinder, otherwise straight there. `stands`: whoever is there stands on
    /// something.
    fn go_to(&mut self, eyes: &Eyes, place: Vec2, stands: bool) {
        if let Some(finder) = &mut self.finder {
            finder.goal = Some(place); // follow_ways does the rest
            // Next to the player, not onto its head.
            let beside = eyes.constants.pathfinding.keep_off * 2.0 * eyes.half.x;
            finder.keep_off = if self.brain.mode == Mode::Chase { beside } else { 0.0 };
            return;
        }
        self.go_straight_to(eyes, place, stands);
    }
}
