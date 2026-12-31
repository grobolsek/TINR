//! The whole game, headless: engine plugins + game plugin, no window.

use tinr_engine::prelude::*;
use tinr_engine::runtime::determinism::checksum;
use tinr_engine::runtime::user_settings::UserSettingsPlugin;
use tinr_engine::scene::level::check_all;
use tinr_game::prelude::*;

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

/// The mouse at (x, y) for one frame, with the drag key held or not, the way the
/// platform does it.
fn mouse(app: &mut App, x: f32, y: f32, down: bool) {
    let mut input = app.world.resource_mut::<RawInput>();
    input.mouse = Vec2::new(x, y);
    if down {
        input.down.insert("e".into());
    } else {
        input.down.remove("e");
    }
    app.frame(1.0 / 60.0);
}

fn circle_pos(app: &mut App) -> Vec2 {
    app.world.query_filtered::<&Transform, With<Circle>>().single(&app.world).unwrap().pos
}

#[test]
fn dragging_moves_the_circle_and_keeps_the_grab_offset() {
    let mut app = app();
    let start = circle_pos(&mut app); // it lies on the platform
    mouse(&mut app, start.x + 10.0, start.y, true); // grab 10px right of the centre
    mouse(&mut app, start.x + 110.0, start.y + 50.0, true);
    let held = circle_pos(&mut app);
    // Not exactly there: gravity pulls it down a bit in every tick.
    assert!(held.distance(start + Vec2::new(100.0, 50.0)) < 0.5, "it is at {held}");

    mouse(&mut app, 300.0, 300.0, false); // released: begins to fall, does not follow
    let released = circle_pos(&mut app);
    assert!(released.distance(held) < 1.0, "it is at {released}");
}

#[test]
fn pressing_outside_the_circle_does_nothing() {
    let mut app = app();
    let start = circle_pos(&mut app);
    mouse(&mut app, 200.0, 200.0, true);
    mouse(&mut app, 250.0, 250.0, true);
    let now = circle_pos(&mut app);
    assert!(now.distance(start) < 0.01, "it is at {now}");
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

/// Presses jump for one frame, then lets go; the speed right after the press (up is
/// below 0).
fn press_jump(app: &mut App) -> f32 {
    hold(app, &["space"], 1);
    let speed = player(app).1.y;
    hold(app, &[], 1);
    speed
}

/// How high the player's feet get with a second jump near the top of the first one.
/// Ends on the ground again.
fn double_jump_height(app: &mut App) -> f32 {
    let start = player(app).0.y;
    press_jump(app);
    hold(app, &[], 20);
    let first = start - player(app).0.y;
    let height = first + jump_height(app, "space", &[]);
    hold(app, &[], 30);
    assert!(player(app).2.on_ground);
    height
}

/// Puts the player on the box and walks it off the right edge, without a jump.
fn walk_off_the_box(app: &mut App) {
    let the_box = named(app, "box");
    let mut q = app.world.query_filtered::<&mut Transform, With<Player>>();
    let on_top = Vec2::new(150.0, FLOOR_Y - BOX_HEIGHT - PLAYER_SIZE.y / 2.0);
    q.single_mut(&mut app.world).unwrap().pos = on_top;
    hold(app, &[], 5);
    assert_eq!(player(app).2.ground, Some(the_box));
    let left = (0..60).any(|_| {
        hold(app, &["d"], 1);
        !player(app).2.on_ground
    });
    assert!(left, "still on the box, at {}", player(app).0);
}

#[test]
fn a_second_jump_in_the_air_goes_higher() {
    let mut app = landed();
    let once = jump_height(&mut app, "space", &[]);
    hold(&mut app, &[], 30);
    let twice = double_jump_height(&mut app);
    assert!(twice > 1.8 * once, "{twice} with two jumps, {once} with one");
}

/// The speed is set, not added to: how fast it falls does not matter.
#[test]
fn a_jump_in_the_air_is_as_strong_while_falling() {
    let mut app = landed();
    let from_the_ground = press_jump(&mut app);
    hold(&mut app, &[], 35);
    assert!(player(&mut app).1.y > 200.0, "it falls by now");
    assert_eq!(press_jump(&mut app), from_the_ground);
}

#[test]
fn a_third_jump_does_nothing() {
    let mut app = landed();
    assert!(press_jump(&mut app) < 0.0);
    hold(&mut app, &[], 20);
    assert!(press_jump(&mut app) < 0.0);
    hold(&mut app, &[], 10);
    let before = player(&mut app).1.y;
    assert!(press_jump(&mut app) > before, "only gravity");
}

#[test]
fn landing_gives_the_jump_in_the_air_back() {
    let mut app = landed();
    let first = double_jump_height(&mut app);
    let second = double_jump_height(&mut app);
    assert!((first - second).abs() < 1.0, "{first}, then {second}");
}

#[test]
fn walking_off_an_edge_leaves_one_jump() {
    let mut app = landed(); // it has not jumped yet
    walk_off_the_box(&mut app);
    assert!(press_jump(&mut app) < 0.0, "the jump in the air");
    hold(&mut app, &[], 5);
    let before = player(&mut app).1.y;
    assert!(press_jump(&mut app) > before, "and no other");
}

#[test]
fn walking_off_an_edge_after_a_double_jump_leaves_one_jump() {
    let mut app = landed();
    double_jump_height(&mut app); // used up, but it has landed since
    walk_off_the_box(&mut app);
    assert!(press_jump(&mut app) < 0.0);
}

/// What prefabs/characters/base.yaml says, so what enemies have.
#[test]
fn without_air_jumps_there_is_no_jump_in_the_air() {
    let mut app = landed();
    let mut q = app.world.query_filtered::<&mut Runner, With<Player>>();
    let mut runner = q.single_mut(&mut app.world).unwrap();
    (runner.air_jumps, runner.air_jumps_left) = (0, 0);
    press_jump(&mut app);
    hold(&mut app, &[], 10); // rising
    let before = player(&mut app).1.y;
    assert!(press_jump(&mut app) > before);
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
    // The ball lies on it, just where the jump ends. This is about the jump.
    let mut q = app.world.query_filtered::<Entity, With<Circle>>();
    let ball = q.single(&app.world).unwrap();
    app.world.despawn(ball);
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
    app.add_plugin(UserSettingsPlugin); // as the platform does it
    let (checked, errors) = check_all(&mut app.world);
    let errors: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
    assert_eq!(errors, Vec::<String>::new());
    // Three atlases, two of animations, 76 prefabs, two levels, two of inputs, the constants,
    // the settings.
    assert_eq!(checked, 88);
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
