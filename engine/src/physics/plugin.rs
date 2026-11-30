//! PhysicsPlugin: the physics components for data files, and the physics systems.

use bevy_ecs::prelude::*;

use super::collision::broad_phase::{BroadPhase, rebuild};
use super::collision::collide::{Contacts, collide};
use super::collision::collider::{Body, Collider};
use super::collision::grounded::{Grounded, update_grounded};
use super::movement::{Gravity, apply_gravity};
use crate::runtime::app::{App, Plugin, phase};
use crate::scene::transform::{integrate, propagate};

/// Gravity before things move (Simulate). Then collisions (Collide): the broad
/// phase rebuilt, collide, Grounded worked out from the contacts, and propagate
/// again so that Gameplay sees where the pushes left things.
pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.register_component::<Collider>("Collider");
        app.register_component::<Body>("Body");
        app.register_component::<Grounded>("Grounded");
        app.world.init_resource::<BroadPhase>();
        app.world.init_resource::<Contacts>();
        app.world.init_resource::<Gravity>();
        app.add_systems(phase::Simulate, apply_gravity.before(integrate));
        app.add_systems(phase::Collide, (rebuild, collide, update_grounded, propagate).chain());
    }
}
