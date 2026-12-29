//! The Brain: how an enemy thinks, and what it is doing now.

use serde::Deserialize;
use tinr_engine::prelude::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    /// Does not know where the player is: stands.
    #[default]
    Idle,
    /// Walks towards the player, as far as there is ground.
    Chase,
    /// On its way to the spot it picked (`Brain::land_x`), through the air.
    Jump,
    /// Close enough: stands still for a moment, so that the player can react.
    WindUp,
    /// Has attacked: stands still, the player's chance to hit back.
    Rest,
    /// Has thrown its weapon: goes to where it lies.
    Fetch,
}

/// How an enemy thinks. The settings come from data, and none has a default.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brain {
    /// How far it sees the player, to the sides and up or down, in pixels.
    pub sight: Vec2,
    /// Keeps after the player for this many seconds when it cannot see it any more.
    pub memory: f32,
    /// Attacks when the player is at most this far to the side.
    pub attack_range: f32,
    /// Seconds between stopping and attacking.
    pub wind_up: f32,
    /// Seconds from the start of an attack until it does something again.
    pub rest: f32,
    /// Jumps over gaps and goes up and down steps, as high as its Runner jumps.
    /// Without it, it never leaves the ground it stands on.
    pub jumps: bool,
    #[serde(skip)]
    pub mode: Mode,
    /// Seconds left of WindUp or Rest.
    #[serde(skip)]
    pub timer: f32,
    /// Seconds left until it forgets the player.
    #[serde(skip)]
    pub remembers: f32,
    /// Where a Jump goes to, along x.
    #[serde(skip)]
    pub land_x: f32,
    /// Where its last Jump of this chase began.
    #[serde(skip)]
    pub came_from: Option<Vec2>,
}

impl Brain {
    /// The chase is over: it does not know where the player is.
    pub(super) fn give_up(&mut self) {
        self.mode = Mode::Idle;
        self.came_from = None;
    }
}
