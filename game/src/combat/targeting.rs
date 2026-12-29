//! What every attack asks: which way, and is something in between?

use tinr_engine::physics::collision::ray::first_solid;
use tinr_engine::prelude::*;

/// From its middle to where its Intent aims (the mouse).
pub fn aim_direction(world: &World, e: Entity) -> Vec2 {
    let at = world.get::<GlobalTransform>(e).map_or(Vec2::ZERO, |t| t.pos);
    let aim = world.get::<Intent>(e).map_or(at, |i| i.aim);
    (aim - at).normalize_or(Vec2::X)
}

/// Whether something solid that never moves is on the straight line between the
/// middles of `a` and `b`.
pub fn wall_between(world: &mut World, a: Entity, b: Entity) -> bool {
    let middle = |e: Entity| world.get::<GlobalTransform>(e).map(|t| t.pos);
    let (Some(from), Some(to)) = (middle(a), middle(b)) else { return false };
    let mut solids = world.query::<(&Collider, &Body, &GlobalTransform)>();
    first_solid(solids.iter(world), from, to).is_some()
}
