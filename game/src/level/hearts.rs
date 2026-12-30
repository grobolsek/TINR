//! The player's health on screen, as hearts.

use tinr_engine::prelude::*;

use crate::characters::player::Player;
use crate::combat::health::Health;

/// Where the pictures are: atlases/ui.yaml.
const ATLAS: &str = "ui";
const FULL: &str = "heart";
const EMPTY: &str = "heart_empty";

/// System (Update, after a restart): a heart for every hp the player can have, full for
/// those it has left. When it is dead there are as many as before, all empty.
pub fn show_hearts(player: Query<&Health, With<Player>>, mut hud: ResMut<Hud>) {
    let (hp, hearts) = match player.single() {
        Ok(health) => (health.hp, health.max.ceil() as usize),
        Err(_) => (0.0, hud.icons.len()),
    };
    // Heart 0 is full above 0 hp, heart 1 above 1...
    let region = |i: usize| if hp > i as f32 { FULL } else { EMPTY };
    hud.icons = (0..hearts).map(|i| Icon::new(ATLAS, region(i))).collect();
}
