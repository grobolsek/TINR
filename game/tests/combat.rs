//! Fighting, headless: thrusts, walls. Everything is placed by hand in the test
//! room, far above its floor, on a small floor of its own.

use tinr_engine::prelude::*;
use tinr_game::{Enemy, GamePlugin, Health, Player};

/// The y at which a character (64 high) stands on the test floor.
const STAND: f32 = -2032.0;

/// The room without its characters, plus a long floor at y = -2000 and the
/// player on it at x = 0, looking right.
fn arena() -> (App, Entity) {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins).add_plugin(GamePlugin);
    app.frame(1.0 / 60.0);
    let mut q = app.world.query_filtered::<Entity, Or<(With<Player>, With<Enemy>)>>();
    for e in q.iter(&app.world).collect::<Vec<_>>() {
        app.world.despawn(e);
    }
    solid(&mut app, Vec2::new(0.0, -1990.0), Vec2::new(4000.0, 20.0));
    let player = spawn_prefab(&mut app.world, "player", Some(Vec2::new(0.0, STAND))).unwrap();
    frames(&mut app, 10);
    (app, player)
}

fn solid(app: &mut App, at: Vec2, size: Vec2) -> Entity {
    let collider = Collider::rect(size.x, size.y).with_layer("World");
    app.world.spawn((Transform::from_pos(at), collider, Body::fixed())).id()
}

/// An enemy standing at `x` that only stands there.
fn dummy(app: &mut App, x: f32) -> Entity {
    spawn_prefab(&mut app.world, "enemies/red", Some(Vec2::new(x, STAND))).unwrap()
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

fn hp(app: &App, e: Entity) -> f32 {
    app.world.get::<Health>(e).map_or(0.0, |h| h.hp)
}

#[test]
fn a_thrust_hurts_what_the_spear_was_already_inside_of_once() {
    let (mut app, _) = arena();
    let enemy = dummy(&mut app, 45.0); // the spear reaches 46 at rest: well inside
    frames(&mut app, 20);
    assert_eq!(hp(&app, enemy), 3.0, "touching is not enough");
    press(&mut app, "mouse_left");
    frames(&mut app, 40);
    assert_eq!(hp(&app, enemy), 2.0, "one thrust, one hit");
    press(&mut app, "mouse_left");
    frames(&mut app, 40);
    assert_eq!(hp(&app, enemy), 1.0, "the next thrust hurts again");
}

#[test]
fn a_thrust_reaches_an_enemy_a_bit_away_but_not_far_away() {
    let (mut app, _) = arena();
    let (near, far) = (dummy(&mut app, 75.0), dummy(&mut app, -300.0));
    press(&mut app, "mouse_left");
    frames(&mut app, 40);
    assert_eq!((hp(&app, near), hp(&app, far)), (2.0, 3.0));
}

#[test]
fn a_wall_in_between_blocks_a_thrust() {
    let (mut app, _) = arena();
    let wall = solid(&mut app, Vec2::new(24.0, STAND), Vec2::new(10.0, 64.0));
    let enemy = dummy(&mut app, 47.0);
    press(&mut app, "mouse_left");
    frames(&mut app, 40);
    assert_eq!(hp(&app, enemy), 3.0);
    app.world.despawn(wall);
    press(&mut app, "mouse_left");
    frames(&mut app, 40);
    assert_eq!(hp(&app, enemy), 2.0, "without the wall it hurts");
}

fn region(app: &App, e: Entity) -> String {
    app.world.get::<Sprite>(e).unwrap().region.clone().unwrap()
}

/// Holds these keys down for `n` frames, then lets go.
fn hold(app: &mut App, keys: &[&str], n: u32) {
    app.world.resource_mut::<RawInput>().down = keys.iter().map(|k| k.to_string()).collect();
    frames(app, n);
    app.world.resource_mut::<RawInput>().down.clear();
}

#[test]
fn the_picture_shows_what_the_player_does() {
    let (mut app, player) = arena();
    let shows = |app: &App, clip: &str| {
        let region = region(app, player);
        assert!(region.starts_with(clip), "{region} is not {clip}");
    };
    shows(&app, "blue_idle");
    hold(&mut app, &["d"], 10);
    shows(&app, "blue_run");
    press(&mut app, "space");
    frames(&mut app, 5);
    shows(&app, "blue_jump");
    frames(&mut app, 80);
    shows(&app, "blue_idle");
    press(&mut app, "mouse_left");
    hold(&mut app, &["d"], 10); // running does not cut the attack short
    shows(&app, "blue_stab");
    frames(&mut app, 20);
    shows(&app, "blue_idle");
}
