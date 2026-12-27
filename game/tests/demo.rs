//! The whole game, headless: engine plugins + game plugin, no window.

use tinr_engine::prelude::*;
use tinr_engine::runtime::determinism::checksum;
use tinr_engine::scene::level::check_all;
use tinr_game::enemy_ai::Brain;
use tinr_game::{Circle, FromLevel, GamePlugin, Player};

// What the data files say: levels/room.yaml, prefabs/player.yaml, world/box.yaml.
const FLOOR_Y: f32 = 260.0;
const BOX_HEIGHT: f32 = 120.0;
const PLAYER_SIZE: Vec2 = Vec2::new(32.0, 64.0);
const RUN_SPEED: f32 = 260.0;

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

// ---- the platformer -----------------------------------------------------------

/// Holds exactly these keys for `frames` frames; a key that was not held the
/// frame before counts as pressed, the way the platform reports it.
fn hold(app: &mut App, keys: &[&str], frames: u32) {
    for _ in 0..frames {
        let mut input = app.world.resource_mut::<RawInput>();
        let before = input.down.clone();
        input.down = keys.iter().map(|k| k.to_string()).collect();
        input.pressed = input.down.difference(&before).cloned().collect();
        app.frame(1.0 / 60.0);
    }
}

fn player(app: &mut App) -> (Vec2, Vec2, Grounded) {
    let mut q = app.world.query_filtered::<(&Transform, &Velocity, &Grounded), With<Player>>();
    let (t, v, g) = q.single(&app.world).unwrap();
    (t.pos, v.v, *g)
}

fn named(app: &mut App, name: &str) -> Entity {
    let mut q = app.world.query::<(Entity, &Name)>();
    q.iter(&app.world).find(|(_, n)| n.as_str() == name).unwrap().0
}

/// The game after the player has fallen onto the floor. The enemy only stands
/// there: these tests are about moving (combat.rs has the AI).
fn landed() -> App {
    let mut app = app();
    let enemy = named(&mut app, "red");
    app.world.entity_mut(enemy).remove::<Brain>();
    hold(&mut app, &[], 90);
    app
}

/// How high the player's feet get after pressing `key` (holding `then` after).
fn jump_height(app: &mut App, key: &str, then: &[&str]) -> f32 {
    let start = player(app).0.y;
    hold(app, &[key], 1);
    let mut top = start;
    for _ in 0..60 {
        hold(app, then, 1);
        top = top.min(player(app).0.y);
    }
    start - top
}

#[test]
fn the_player_falls_onto_the_floor() {
    let mut app = landed();
    let floor = named(&mut app, "floor");
    let (pos, vel, grounded) = player(&mut app);
    assert!((pos.y - (FLOOR_Y - PLAYER_SIZE.y / 2.0)).abs() < 1e-3);
    assert_eq!(vel, Vec2::ZERO);
    assert_eq!(grounded.ground, Some(floor));
}

#[test]
fn a_and_d_run_left_and_right() {
    let mut app = landed();
    let x = player(&mut app).0.x;
    hold(&mut app, &["d"], 30);
    let (pos, vel, _) = player(&mut app);
    assert!(pos.x > x + 50.0);
    assert_eq!(vel.x, RUN_SPEED);
    hold(&mut app, &["a"], 60);
    assert_eq!(player(&mut app).1.x, -RUN_SPEED);
    hold(&mut app, &[], 30); // let go: stops
    assert_eq!(player(&mut app).1.x, 0.0);
}

#[test]
fn a_jump_clears_the_box_but_not_by_much() {
    let mut app = landed();
    let space = jump_height(&mut app, "space", &[]);
    assert!(space > BOX_HEIGHT && space < BOX_HEIGHT + 20.0, "jump height {space}");
    hold(&mut app, &[], 60);
    let w = jump_height(&mut app, "w", &[]);
    assert_eq!(w, space); // W jumps the same
    hold(&mut app, &[], 60);
    let fast_fall = jump_height(&mut app, "w", &["s"]);
    assert!(fast_fall < space - 20.0); // S pulls down harder
}

#[test]
fn no_jump_in_the_air() {
    let mut app = landed();
    hold(&mut app, &["space"], 1);
    hold(&mut app, &[], 10); // rising
    let v = player(&mut app).1.y;
    hold(&mut app, &["space"], 1); // a second press in the air does nothing
    assert!(player(&mut app).1.y > v);
}

#[test]
fn the_player_can_jump_onto_the_box() {
    let mut app = landed();
    let the_box = named(&mut app, "box");
    // Run right, jump a little before the box, keep running: lands on top of it.
    while player(&mut app).0.x < 40.0 {
        hold(&mut app, &["d"], 1);
    }
    hold(&mut app, &["d", "space"], 1);
    hold(&mut app, &["d"], 20);
    hold(&mut app, &[], 60);
    let (pos, _, grounded) = player(&mut app);
    assert_eq!(grounded.ground, Some(the_box), "player at {pos}");
    assert!((pos.y - (FLOOR_Y - BOX_HEIGHT - PLAYER_SIZE.y / 2.0)).abs() < 1e-3);
}

#[test]
fn the_walls_keep_the_player_in() {
    let mut app = landed();
    hold(&mut app, &["a"], 240);
    let x = player(&mut app).0.x;
    assert!((x - (-380.0 + PLAYER_SIZE.x / 2.0)).abs() < 1e-3);
}

#[test]
fn the_platform_is_reached_from_the_box_not_from_the_floor() {
    let mut app = landed();
    let platform = named(&mut app, "platform");
    // From the floor, right under it: the jump is too low (it bumps its head).
    let mut q = app.world.query_filtered::<&mut Transform, With<Player>>();
    q.single_mut(&mut app.world).unwrap().pos.x = -60.0;
    hold(&mut app, &[], 30);
    hold(&mut app, &["space"], 1);
    hold(&mut app, &[], 90);
    assert_ne!(player(&mut app).2.ground, Some(platform));

    // From the top of the box, jumping left: lands on it.
    let box_top = FLOOR_Y - BOX_HEIGHT - PLAYER_SIZE.y / 2.0;
    let mut q = app.world.query_filtered::<&mut Transform, With<Player>>();
    q.single_mut(&mut app.world).unwrap().pos = Vec2::new(130.0, box_top);
    hold(&mut app, &[], 30);
    hold(&mut app, &["a", "space"], 1);
    hold(&mut app, &["a"], 30);
    hold(&mut app, &[], 60);
    assert_eq!(player(&mut app).2.ground, Some(platform), "player at {}", player(&mut app).0);
}

// ---- the data -----------------------------------------------------------------

#[test]
fn the_game_data_has_no_mistakes() {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins).add_plugin(GamePlugin);
    let (checked, errors) = check_all(&mut app.world);
    let errors: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
    assert_eq!(errors, Vec::<String>::new());
    assert_eq!(checked, 84); // three atlases, two of animations, 76 prefabs, two levels and input.yaml
}

#[test]
fn reloading_the_data_starts_the_room_again() {
    let mut app = landed();
    hold(&mut app, &["d"], 30);
    fire(&mut app.world, GameEvent::new("DataReloaded"));
    assert_eq!(player(&mut app).0, Vec2::new(-250.0, 100.0)); // back at the start
    assert_eq!(app.world.query::<&FromLevel>().iter(&app.world).count(), 8); // with the enemy
    hold(&mut app, &[], 90);
    assert!(player(&mut app).2.on_ground); // and it plays on
}

#[test]
fn same_input_same_game() {
    let run = || {
        let mut app = app();
        hold(&mut app, &["d"], 60);
        hold(&mut app, &["a", "space"], 60);
        checksum(&mut app.world)
    };
    assert_eq!(run(), run());
}
