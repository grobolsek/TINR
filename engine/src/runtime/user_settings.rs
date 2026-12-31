//! What whoever plays can set: the window, how fast it is drawn, and what is shown over
//! the game. Only data: the platform does what it says. None of it changes the rules, so
//! the game goes the same way with any of them.
//!
//! ```yaml
//! # settings/settings.yaml has all of them; settings/user.yaml what is different
//! max_fps: 60
//! ```

use bevy_ecs::prelude::*;
use serde::Deserialize;

use crate::runtime::app::{App, Plugin};

/// Whether a new picture waits for the monitor. Written in data as `off`, `on` or
/// `adaptive`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Vsync {
    /// Never: as many frames as it can, but the picture can tear.
    Off,
    /// Always.
    On,
    /// Only if the frame is in time; a late one is shown at once instead of at the next
    /// turn of the monitor. Not every graphics driver can do it.
    Adaptive,
}

/// Every setting has to be in settings.yaml: none has a default here.
#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserSettings {
    /// Counts from the next start of the game, like window_size.
    pub vsync: Vsync,
    /// The most frames a second; 0 is no limit.
    pub max_fps: u32,
    /// Width and height, in pixels.
    pub window_size: [u32; 2],
    pub fullscreen: bool,
    /// How big the text and the pictures over the game are: so many pixels on screen for
    /// one pixel of art.
    pub hud_scale: f32,
    /// What is shown at the start; keys show and hide it later (DebugDraw).
    pub show_fps: bool,
    pub show_hitboxes: bool,
}

/// Reads the UserSettings from the folder `settings`. The platform adds it.
pub struct UserSettingsPlugin;

impl Plugin for UserSettingsPlugin {
    fn build(&self, app: &mut App) {
        app.register_user_settings::<UserSettings>("settings/settings", "settings/user");
    }
}
