//! Pausing, and starting the level again, with the real keys.

use tinr_engine::prelude::*;
use tinr_game::prelude::*;

/// The game with this level, after half a second.
fn play(level: &str) -> App {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins).add_plugin(GamePlugin);
    app.world.insert_resource(StartLevel(level.into()));
    frames(&mut app, 30);
    app
}

fn frames(app: &mut App, n: u32) {
    for _ in 0..n {
        app.frame(1.0 / 60.0);
    }
}

/// Presses a key or button for one frame.
fn press(app: &mut App, key: &str) {
    let mut input = app.world.resource_mut::<RawInput>();
    input.down.insert(key.into());
    input.pressed.insert(key.into());
    app.frame(1.0 / 60.0);
    let mut input = app.world.resource_mut::<RawInput>();
    input.down.clear();
    input.pressed.clear();
}

fn player(app: &mut App) -> Option<Entity> {
    app.world.query_filtered::<Entity, With<Player>>().iter(&app.world).next()
}

fn height(app: &mut App) -> f32 {
    let player = player(app).expect("the player is alive");
    app.world.get::<Transform>(player).unwrap().pos.y
}

fn tick(app: &App) -> u64 {
    app.world.resource::<Time>().tick
}

/// How many things there are, and how many of them are weapons.
fn count(app: &mut App) -> (usize, usize) {
    let all = app.world.query::<&Transform>().iter(&app.world).count();
    (all, app.world.query::<&Weapon>().iter(&app.world).count())
}

#[test]
fn pause_stops_the_game_until_it_is_pressed_again() {
    let mut app = play("room");
    press(&mut app, "p");
    let stopped = tick(&app);
    frames(&mut app, 60);
    assert_eq!(tick(&app), stopped);
    assert_eq!(app.world.resource::<Hud>().lines, ["Points: 0", "PAUSED"]);
    press(&mut app, "p");
    assert_eq!(app.world.resource::<Hud>().lines, ["Points: 0"]);
    frames(&mut app, 60);
    assert!(tick(&app) >= stopped + 59, "{} ticks", tick(&app) - stopped);
}

#[test]
fn a_jump_pressed_during_the_pause_does_not_happen_after_it() {
    let mut app = play("room");
    let before = height(&mut app);
    press(&mut app, "p");
    press(&mut app, "space");
    press(&mut app, "p");
    frames(&mut app, 10);
    assert!((height(&mut app) - before).abs() < 1.0, "it is {} up", before - height(&mut app));
    press(&mut app, "space");
    frames(&mut app, 10);
    assert!(before - height(&mut app) > 50.0, "now it jumps");
}

#[test]
fn restart_brings_everything_back() {
    for level in ["room", "ruins"] {
        let mut app = play(level);
        let before = count(&mut app);
        press(&mut app, "mouse_right"); // the spear is thrown...
        frames(&mut app, 60);
        let dead = player(&mut app).unwrap();
        app.world.despawn(dead); // ...and the player is gone
        app.world.resource_mut::<Score>().points = 5;
        frames(&mut app, 5);

        press(&mut app, "r");
        assert!(player(&mut app).is_some(), "{level}");
        assert_eq!(count(&mut app), before, "{level}: nothing is missing or there twice");
        assert_eq!(app.world.resource::<Score>().points, 0);
        assert_eq!(app.world.resource::<Hud>().lines, ["Points: 0"]);
    }
}

#[test]
fn restart_ends_the_pause() {
    let mut app = play("room");
    press(&mut app, "p");
    press(&mut app, "r");
    let restarted = tick(&app);
    frames(&mut app, 10);
    assert!(tick(&app) > restarted);
}

/// Restarted while paused, so that no tick has moved anything yet: what is drawn in the
/// same frame is already where the level says.
#[test]
fn the_new_level_is_drawn_in_its_place_at_once() {
    let mut app = play("room");
    press(&mut app, "p");
    frames(&mut app, 2);
    press(&mut app, "r");
    let mut q = app.world.query_filtered::<(&Transform, &GlobalTransform), Without<ChildOf>>();
    for (placed, drawn) in q.iter(&app.world) {
        assert_eq!(placed.pos, drawn.pos);
    }
}
