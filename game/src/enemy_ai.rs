//! Enemy AI. It only decides: it fills the Intent (which way to go) and starts
//! the attack. Moving, turning, animating and hurting are the same code as for
//! the player.
//!
//! Idle -> sees the player -> Chase -> close enough -> WindUp -> attacks -> Rest -> ...

use serde::Deserialize;
use tinr_engine::physics::collision::ray::first_solid;
use tinr_engine::prelude::*;

use crate::combat::attack;
use crate::{Facing, Player};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    /// Does not see the player: stands.
    #[default]
    Idle,
    /// Walks towards the player, as far as there is ground.
    Chase,
    /// Close enough: stands still for a moment, so that the player can react.
    WindUp,
    /// Has attacked: stands still, the player's chance to hit back.
    Rest,
}

/// How an enemy thinks. The settings come from data, and none has a default.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brain {
    /// How far it sees the player, to the sides and up or down, in pixels.
    pub sight: Vec2,
    /// Attacks when the player is at most this far to the side.
    pub attack_range: f32,
    /// Seconds between stopping and attacking.
    pub wind_up: f32,
    /// Seconds from the start of an attack until it does something again.
    pub rest: f32,
    #[serde(skip)]
    pub mode: Mode,
    /// Seconds left of WindUp or Rest.
    #[serde(skip)]
    pub timer: f32,
}

/// How far ahead of its middle, and how far below it, there must be ground to walk on.
const STEP: Vec2 = Vec2::new(24.0, 48.0);

/// System (Decide, before anything reads the Intent).
pub fn think(
    time: Res<Time>,
    players: Query<&GlobalTransform, With<Player>>,
    solids: Query<(&Collider, &Body, &GlobalTransform)>,
    mut enemies: Query<(Entity, &mut Brain, &mut Intent, &mut Facing, &GlobalTransform)>,
    mut commands: Commands,
) {
    let player = players.iter().next().map(|t| t.pos);
    let blocked = |from: Vec2, to: Vec2| first_solid(solids.iter(), from, to).is_some();

    for (me, mut brain, mut intent, mut facing, at) in &mut enemies {
        intent.dir = Vec2::ZERO; // stands, unless it decides to walk below
        brain.timer = (brain.timer - time.dt as f32).max(0.0);

        // Something started is finished, wherever the player is now.
        match brain.mode {
            Mode::WindUp if brain.timer == 0.0 => {
                commands.queue(move |world: &mut World| attack(world, me));
                brain.mode = Mode::Rest;
                brain.timer = brain.rest;
                continue;
            }
            Mode::WindUp | Mode::Rest if brain.timer > 0.0 => continue,
            _ => {}
        }

        // The way to the player, if it sees it: near enough and no wall in between.
        let sees = |to: &Vec2| {
            to.abs().cmple(brain.sight).all() && !blocked(at.pos, at.pos + *to)
        };
        let Some(to) = player.map(|p| p - at.pos).filter(sees) else {
            brain.mode = Mode::Idle;
            continue;
        };
        facing.dir = to.x.signum();
        if to.x.abs() <= brain.attack_range {
            brain.mode = Mode::WindUp;
            brain.timer = brain.wind_up;
        } else {
            brain.mode = Mode::Chase;
            let ahead = at.pos + Vec2::new(STEP.x * facing.dir, 0.0);
            if blocked(ahead, ahead + Vec2::new(0.0, STEP.y)) {
                intent.dir.x = facing.dir; // there is ground to step on
            }
        }
    }
}
