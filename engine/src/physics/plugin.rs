//! PhysicsPlugin: adds the physics systems to the Collide phase.

use bevy_ecs::prelude::*;

use super::collision::broad_phase::{BroadPhase, rebuild};
use super::collision::collide::{Contacts, collide};
use super::collision::grounded::update_grounded;
use super::movement::{Gravity, apply_gravity};
use crate::runtime::app::{App, Plugin, phase};
use crate::scene::transform::{integrate, propagate};

/// Gravity before things move (Simulate). Then collisions (Collide): the broad
/// phase rebuilt, collide, Grounded worked out from the contacts, and propagate
/// again so that Gameplay sees where the pushes left things.
pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.world.init_resource::<BroadPhase>();
        app.world.init_resource::<Contacts>();
        app.world.init_resource::<Gravity>();
        app.add_systems(phase::Simulate, apply_gravity.before(integrate));
        app.add_systems(phase::Collide, (rebuild, collide, update_grounded, propagate).chain());
    }
}
