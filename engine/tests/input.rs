//! Part 3: input actions, Intent and Input events.

use tinr_engine::prelude::*;

const INPUT: &str = "\
bindings:
  move_left: [a, left]
  move_right: [d, right]
  move_up: [w, up]
  move_down: [s, down]
  fire: [mouse_left, space]
";

#[derive(Resource, Default)]
struct Fired(u32);

/// An App with input.yaml in memory and a player that counts its Input.fire events.
fn app_with_player() -> (App, Entity) {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins);
    app.world.resource_mut::<Assets>().add("settings/inputs/input", INPUT);
    app.world.init_resource::<Fired>();
    app.world.resource_mut::<EventBus>().observe("Input.fire", |world, _| {
        world.resource_mut::<Fired>().0 += 1;
    });
    let player = (Transform::default(), Velocity::default(), MoveSpeed { speed: 100.0 });
    let player = app.world.spawn((player, PlayerControlled, Intent::default())).id();
    (app, player)
}

/// One frame with these keys held and these pressed, as the platform reports them.
fn frame(app: &mut App, down: &[&str], pressed: &[&str], seconds: f64) {
    let mut raw = app.world.resource_mut::<RawInput>();
    raw.down = down.iter().map(|k| k.to_string()).collect();
    raw.pressed = pressed.iter().map(|k| k.to_string()).collect();
    app.frame(seconds);
}

#[test]
fn held_actions_move_the_player_at_its_speed() {
    let (mut app, player) = app_with_player();
    frame(&mut app, &["d", "s"], &[], 1.0 / 60.0); // right and down
    let v = app.world.get::<Velocity>(player).unwrap().v;
    assert!((v.length() - 100.0).abs() < 1e-3); // diagonals are not faster
    assert!(v.x > 0.0 && v.y > 0.0);
}

#[test]
fn a_press_fires_once_even_in_a_frame_with_two_ticks() {
    let (mut app, _) = app_with_player();
    frame(&mut app, &["space"], &["space"], 2.0 / 60.0);
    assert_eq!(app.world.resource::<Fired>().0, 1);
}

#[test]
fn a_press_in_a_frame_without_a_tick_waits_for_the_next_tick() {
    let (mut app, _) = app_with_player();
    frame(&mut app, &["mouse_left"], &["mouse_left"], 0.001); // too short for a tick
    assert_eq!(app.world.resource::<Fired>().0, 0);
    frame(&mut app, &[], &[], 1.0 / 60.0);
    assert_eq!(app.world.resource::<Fired>().0, 1);
}

#[test]
fn without_a_move_speed_the_intent_is_set_but_velocity_is_left_alone() {
    let (mut app, player) = app_with_player();
    app.world.entity_mut(player).remove::<MoveSpeed>();
    app.world.get_mut::<Velocity>(player).unwrap().v = Vec2::new(0.0, 50.0); // falling
    frame(&mut app, &["d"], &[], 1.0 / 60.0);
    assert_eq!(app.world.get::<Intent>(player).unwrap().dir, Vec2::X);
    assert_eq!(app.world.get::<Velocity>(player).unwrap().v, Vec2::new(0.0, 50.0));
}
