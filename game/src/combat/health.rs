//! How much something can take, and what damage does.

use serde::Deserialize;
use tinr_engine::prelude::*;

/// How much it can take: the player, enemies, anything breakable.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Health {
    /// What is left; at 0 or below the entity is despawned.
    pub hp: f32,
    /// The most it can have. The player has this many hearts on screen.
    pub max: f32,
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
