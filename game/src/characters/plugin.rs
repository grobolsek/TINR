//! CharactersPlugin: the parts every character has, and the systems that move them.

use tinr_engine::graphics::animation::animate;
use tinr_engine::input::actions::player_intent;
use tinr_engine::prelude::*;

use super::animation::choose_clip;
use super::dash::{Dash, buffer_dash, move_dash};
use super::enemy::Enemy;
use super::facing::{Facing, face_sprite, turn_to_intent};
use super::player::{Player, buffer_jump, player_fast_fall};
use super::runner::{Runner, move_runner};

pub struct CharactersPlugin;

impl Plugin for CharactersPlugin {
    fn build(&self, app: &mut App) {
        app.register_component::<Player>("Player");
        app.register_component::<Enemy>("Enemy");
        app.register_component::<Runner>("Runner");
        app.register_component::<Facing>("Facing");
        app.register_component::<Dash>("Dash");
        // After player_intent: the Intent is this tick's, and a jump pressed this
        // tick is already waiting.
        app.add_systems(
            phase::Decide,
            (
                player_fast_fall.after(player_intent),
                move_runner.after(player_fast_fall),
                turn_to_intent.after(player_intent).before(animate),
                // After move_runner, which would slow the dash down again.
                move_dash.after(move_runner).after(turn_to_intent),
                face_sprite.after(turn_to_intent),
                choose_clip.after(player_intent).before(animate),
            ),
        );
        app.world.resource_mut::<EventBus>().observe("Input.jump", buffer_jump);
        app.world.resource_mut::<EventBus>().observe("Input.dash", buffer_dash);
    }
}
