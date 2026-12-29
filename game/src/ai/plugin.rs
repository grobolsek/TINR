//! AiPlugin: what enemies think with.

use tinr_engine::prelude::*;

use super::brain::Brain;
use super::pathfinding::follow::{Pathfinder, follow_ways, show_ways};
use super::pathfinding::way_map::WayMaps;
use super::think::think;
use crate::characters::animation::choose_clip;
use crate::characters::facing::turn_to_intent;
use crate::characters::runner::move_runner;

pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.register_component::<Brain>("Brain");
        app.register_component::<Pathfinder>("Pathfinder");
        app.world.init_resource::<WayMaps>();
        // Before everything that reads the Intent.
        app.add_systems(
            phase::Decide,
            (think, follow_ways)
                .chain()
                .before(move_runner)
                .before(turn_to_intent)
                .before(choose_clip),
        );
        app.add_systems(phase::Update, show_ways);
    }
}
