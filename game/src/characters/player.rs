//! The player: the character that the keys steer.

use serde::Deserialize;
use tinr_engine::prelude::*;

use super::runner::Runner;

/// The player: the entity the keys steer. A marker: how it moves is in Runner
/// and Facing, which enemies can have too.
#[derive(Component, Debug, Clone, Default, Deserialize)]
pub struct Player;

/// Handler for "Input.jump": remember the press, so one just before landing counts.
pub fn buffer_jump(world: &mut World, ev: &mut GameEvent) {
    if let Some(mut runner) = ev.target.and_then(|e| world.get_mut::<Runner>(e)) {
        runner.jump_buffer_left = runner.jump_buffer;
    }
}

/// System (Decide): the player's fast_fall key asks its Runner to fall faster.
/// The only place a Runner is steered by the keyboard; AI sets fast_falling itself.
pub fn player_fast_fall(
    actions: Res<ActionState>,
    mut runners: Query<&mut Runner, With<PlayerControlled>>,
) {
    for mut runner in &mut runners {
        runner.fast_falling = actions.is_down("fast_fall");
    }
}
