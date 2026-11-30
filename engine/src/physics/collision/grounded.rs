//! Grounded: is an entity standing on something? Worked out every tick from
//! the contacts, after they are resolved.

use bevy_ecs::prelude::*;
use serde::Deserialize;

use super::collide::Contacts;
use super::collider::{Body, Collider};
use crate::Vec2;
use crate::physics::movement::Gravity;

/// How flat something must be to stand on: the contact normal and "down" must
/// line up at least this much (0.7 is about 45 degrees). Steeper is a wall.
pub const GROUND_SLOPE: f32 = 0.7;

/// Add it to an entity to have it kept up to date (the player, enemies that
/// jump). Only solid contacts count: both sides have a Body and neither is a
/// sensor, because only those push. Data writes `Grounded: {}`: what it holds
/// is worked out, never set.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grounded {
    #[serde(skip)]
    pub on_ground: bool,
    /// What it stands on (the first, in Seq order, if several).
    #[serde(skip)]
    pub ground: Option<Entity>,
    /// The ground's surface direction, pointing up out of it (for slopes).
    #[serde(skip)]
    pub normal: Vec2,
}

/// System (Collide, after collide): set every Grounded from this tick's contacts.
pub fn update_grounded(
    contacts: Res<Contacts>,
    gravity: Res<Gravity>,
    solids: Query<(&Collider, &Body)>,
    mut grounded: Query<&mut Grounded>,
) {
    for mut g in &mut grounded {
        *g = Grounded::default();
    }
    let down = gravity.down_dir();
    let solid = |e: Entity| solids.get(e).is_ok_and(|(collider, _)| !collider.sensor);
    for t in &contacts.touching {
        if !solid(t.a) || !solid(t.b) {
            continue;
        }
        // For each side: the normal points from it into the other one.
        for (me, other, normal) in [(t.a, t.b, t.contact.normal), (t.b, t.a, -t.contact.normal)] {
            let Ok(mut g) = grounded.get_mut(me) else { continue };
            if !g.on_ground && normal.dot(down) >= GROUND_SLOPE {
                *g = Grounded { on_ground: true, ground: Some(other), normal: -normal };
            }
        }
    }
}
