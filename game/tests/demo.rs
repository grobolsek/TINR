//! The whole game, headless: engine plugins + game plugin, no window.

use tinr_engine::prelude::*;
use tinr_game::{Circle, GamePlugin};

fn app() -> App {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins).add_plugin(GamePlugin);
    app.frame(1.0 / 60.0);
    app
}

/// Holds or releases the mouse at (x, y) for one frame, the way the platform does.
fn mouse(app: &mut App, x: f32, y: f32, down: bool) {
    let mut input = app.world.resource_mut::<RawInput>();
    input.mouse = Vec2::new(x, y);
    if down {
        input.down.insert("mouse_left".into());
    } else {
        input.down.remove("mouse_left");
    }
    app.frame(1.0 / 60.0);
}

fn circle_pos(app: &mut App) -> Vec2 {
    app.world.query_filtered::<&Transform, With<Circle>>().single(&app.world).unwrap().pos
}

#[test]
fn dragging_moves_the_circle_and_keeps_the_grab_offset() {
    let mut app = app();
    mouse(&mut app, 10.0, 0.0, true); // grab 10px right of the centre
    mouse(&mut app, 110.0, 50.0, true);
    assert_eq!(circle_pos(&mut app), Vec2::new(100.0, 50.0));

    mouse(&mut app, 300.0, 300.0, false); // released: stays where it was
    assert_eq!(circle_pos(&mut app), Vec2::new(100.0, 50.0));
}

#[test]
fn pressing_outside_the_circle_does_nothing() {
    let mut app = app();
    mouse(&mut app, 200.0, 200.0, true);
    mouse(&mut app, 250.0, 250.0, true);
    assert_eq!(circle_pos(&mut app), Vec2::ZERO);
}
