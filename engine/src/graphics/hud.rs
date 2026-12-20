//! Text drawn over the game, in screen space (score, lives...). Only data: the
//! platform draws it, top-left, one line under the other.

use bevy_ecs::prelude::*;

/// The lines of text shown over the game. Game code writes them; RenderPlugin
/// creates the resource, empty.
#[derive(Resource, Debug, Default, Clone)]
pub struct Hud {
    pub lines: Vec<String>,
}
