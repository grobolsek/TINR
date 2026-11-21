//! The game: everything specific to this game lives here, as one plugin.
//!
//! One circle. Hold the left mouse button on it and drag it around.

use tinr_engine::prelude::*;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(phase::Startup, spawn);
        app.add_systems(phase::Decide, drag);
    }
}

/// The circle you drag. `grab` is where the mouse holds it (circle position
/// minus mouse position), or None when it is not being dragged.
#[derive(Component, Default)]
pub struct Circle {
    pub grab: Option<Vec2>,
}

fn spawn(mut commands: Commands) {
    commands.spawn((
        Name::new("circle"),
        Circle::default(),
        Transform::default(),
        Sprite::circle(36.0, [250, 200, 70]),
    ));
}

fn drag(input: Res<RawInput>, mut circles: Query<(&mut Circle, &mut Transform, &Sprite)>) {
    let down = input.is_down("mouse_left");
    for (mut circle, mut t, sprite) in &mut circles {
        if !down {
            circle.grab = None;
            continue;
        }
        if circle.grab.is_none() && t.pos.distance(input.mouse) <= sprite.radius * t.scale {
            circle.grab = Some(t.pos - input.mouse);
        }
        if let Some(offset) = circle.grab {
            t.pos = input.mouse + offset;
        }
    }
}
