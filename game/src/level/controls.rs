//! The keys that are for the game and not for the player: pausing, and starting the
//! level again. They look at the keys themselves and not at "Input.<action>" events:
//! those come from a tick and go to the player, so there are none while the game is
//! paused, or when the player is dead.

use tinr_engine::input::actions::InputBindings;
use tinr_engine::prelude::*;

use super::load::restart;

/// System (Update): the pause action stops the game, and lets it go on.
pub fn pause(
    raw: Res<RawInput>,
    bindings: Res<InputBindings>,
    mut time: ResMut<Time>,
    mut actions: ResMut<ActionState>,
) {
    if time.paused {
        actions.just_pressed.clear(); // or a jump asked for now would come after the pause
    }
    if bindings.just_pressed(&raw, "pause") {
        time.paused = !time.paused;
    }
}

/// System (Update, before propagate, so that nothing of the new level is drawn where it
/// is not): the restart action starts the level again, paused or not.
pub fn restart_on_key(world: &mut World) {
    let raw = world.resource::<RawInput>();
    if world.resource::<InputBindings>().just_pressed(raw, "restart") {
        restart(world);
        world.resource_mut::<Time>().paused = false;
    }
}
