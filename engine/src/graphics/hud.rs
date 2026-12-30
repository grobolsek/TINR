//! What is drawn over the game, in screen space (score, lives...). Only data: the
//! platform draws it. Text is top-left, one line under the other; pictures are
//! top-right, in a row.

use bevy_ecs::prelude::*;

/// What is shown over the game. Game code writes it; RenderPlugin creates the
/// resource, empty.
#[derive(Resource, Debug, Default, Clone)]
pub struct Hud {
    pub lines: Vec<String>,
    /// From left to right; the last one is in the corner.
    pub icons: Vec<Icon>,
}

/// A picture from an atlas, named as in a Sprite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Icon {
    pub atlas: String,
    pub region: String,
}

impl Icon {
    pub fn new(atlas: &str, region: &str) -> Self {
        Self { atlas: atlas.into(), region: region.into() }
    }
}
