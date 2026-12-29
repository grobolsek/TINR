//! Weapons: what can be held in a hand.

use serde::Deserialize;
use tinr_engine::prelude::*;

/// Something held in a hand: a child of an entity with a Hand.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weapon {
    /// Where the weapon's middle is, measured from the hand, when the hand's
    /// angle is 0 and the holder faces right. Default [0, 0]: the middle is in the hand.
    #[serde(default)]
    pub center: Vec2,
    /// Taken from the Health of what it hits. Default 1.
    #[serde(default = "one")]
    pub damage: f32,
    /// How fast it flies when thrown, in pixels per second. Default 0: it cannot
    /// be thrown. How much it falls on the way is its Body's gravity_scale.
    #[serde(default)]
    pub throw_speed: f32,
    /// Whom the current attack has already hurt: each only once. State, not in data.
    #[serde(skip)]
    pub hurt: Vec<Entity>,
}

/// 1: serde's default for a single field must be a function.
fn one() -> f32 {
    1.0
}

/// The weapon in its hand: its first child that is one.
pub fn held_weapon(world: &World, holder: Entity) -> Option<Entity> {
    world.get::<Children>(holder)?.iter().find(|c| world.get::<Weapon>(*c).is_some())
}
