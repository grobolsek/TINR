//! The player's health on screen, as hearts.

use tinr_engine::prelude::*;

use crate::characters::player::Player;
use crate::combat::health::Health;

/// Where the pictures are: atlases/ui.yaml.
const ATLAS: &str = "ui";
const FULL: &str = "heart";
const HALF: &str = "heart_half";
const EMPTY: &str = "heart_empty";

/// System (Update, after a restart): a heart for every hp the player can have, full for
/// those it has left, and half for a part of one. When it is dead there are as many as
/// before, all empty.
pub fn show_hearts(player: Query<&Health, With<Player>>, mut hud: ResMut<Hud>) {
    let (hp, hearts) = match player.single() {
        Ok(health) => (health.hp, health.max.ceil() as usize),
        Err(_) => (0.0, hud.icons.len()),
    };
    // What is left for heart i, after the hearts before it have taken theirs.
    let region = |i: usize| match hp - i as f32 {
        left if left >= 1.0 => FULL,
        left if left > 0.0 => HALF,
        _ => EMPTY,
    };
    hud.icons = (0..hearts).map(|i| Icon::new(ATLAS, region(i))).collect();
}
