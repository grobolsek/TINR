//! Points.

use tinr_engine::prelude::*;

use crate::characters::enemy::Enemy;

/// Points: one for every enemy killed. Starts again with the room.
#[derive(Resource, Debug, Default)]
pub struct Score {
    pub points: u32,
}

/// Handler for "Killed": an enemy killed is a point.
pub fn count_kill(world: &mut World, ev: &mut GameEvent) {
    let Some(killed) = ev.target else { return };
    if world.get::<Enemy>(killed).is_none() {
        return; // the player dying is no point
    }
    let mut score = world.resource_mut::<Score>();
    score.points += 1;
    let text = format!("+1 point ({})", score.points);
    world.resource_mut::<Log>().info(text);
}

/// System (Update): the score on screen.
pub fn show_score(score: Res<Score>, mut hud: ResMut<Hud>) {
    hud.lines = vec![format!("Points: {}", score.points)];
}
