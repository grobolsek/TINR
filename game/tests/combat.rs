//! Fighting, headless: thrusts, walls. Everything is placed by hand in the test
//! room, far above its floor, on a small floor of its own.

use tinr_engine::prelude::*;
use tinr_game::combat::attacks::melee::attack;
use tinr_game::combat::attacks::throwing::flight::Thrown;
use tinr_game::combat::health::damage;
use tinr_game::prelude::*;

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

/// An enemy at `x`.
fn enemy(app: &mut App, x: f32) -> Entity {
    spawn_prefab(&mut app.world, "enemies/red", Some(Vec2::new(x, STAND))).unwrap()
}

/// An enemy at `x` that only stands there.
fn dummy(app: &mut App, x: f32) -> Entity {
    let e = enemy(app, x);
    app.world.entity_mut(e).remove::<Brain>();
    e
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

// ---- attacking towards the mouse ------------------------------------------------

fn looks_left(app: &App, e: Entity) -> bool {
    app.world.get::<Facing>(e).unwrap().dir < 0.0
}

/// Points the mouse to the left or right of the player and presses the attack button,
/// with these keys held down.
fn thrust(app: &mut App, player: Entity, side: f32, keys: &[&str]) {
    let at = app.world.get::<Transform>(player).unwrap().pos;
    let mut input = app.world.resource_mut::<RawInput>();
    input.mouse = at + Vec2::new(200.0 * side, 0.0);
    input.down = keys.iter().map(|k| k.to_string()).collect();
    press(app, "mouse_left");
}

#[test]
fn an_attack_turns_the_player_to_the_mouse() {
    let (mut app, player) = arena();
    let behind = dummy(&mut app, -45.0);
    assert!(!looks_left(&app, player));
    thrust(&mut app, player, -1.0, &[]);
    assert!(looks_left(&app, player));
    frames(&mut app, 40);
    assert_eq!(hp(&app, behind), 2.0, "and it hurts who is there");
    thrust(&mut app, player, 1.0, &[]);
    assert!(!looks_left(&app, player), "and back");
}

#[test]
fn a_run_key_does_not_turn_the_player_during_an_attack() {
    let (mut app, player) = arena();
    hold(&mut app, &["d"], 10);
    let x = app.world.get::<Transform>(player).unwrap().pos.x;
    thrust(&mut app, player, -1.0, &["d"]);
    hold(&mut app, &["d"], 5);
    assert!(looks_left(&app, player), "it attacks to the left...");
    assert!(app.world.get::<Transform>(player).unwrap().pos.x > x + 10.0, "...and runs right");
    hold(&mut app, &["d"], 40);
    assert!(!looks_left(&app, player), "after the attack it looks where it runs");
}

#[test]
fn a_press_during_an_attack_does_not_turn_the_player() {
    let (mut app, player) = arena();
    thrust(&mut app, player, -1.0, &[]);
    frames(&mut app, 3);
    thrust(&mut app, player, 1.0, &[]);
    assert!(looks_left(&app, player));
}

// ---- throwing -----------------------------------------------------------------

/// Points the mouse at `aim` and presses the throw button.
fn throw(app: &mut App, aim: Vec2) {
    app.world.resource_mut::<RawInput>().mouse = aim;
    press(app, "mouse_right");
}

/// The player's spear, while it is not in the hand.
fn spear(app: &mut App) -> Option<(Vec2, Thrown)> {
    let mut q = app.world.query::<(&Transform, &Thrown)>();
    q.iter(&app.world).next().map(|(t, thrown)| (t.pos, thrown.clone()))
}

#[test]
fn a_thrown_spear_is_gone_until_it_is_picked_up() {
    let (mut app, player) = arena();
    assert!(held_weapon(&app.world, player).is_some());
    throw(&mut app, Vec2::new(300.0, STAND - 60.0));
    frames(&mut app, 90);
    let (at, thrown) = spear(&mut app).expect("it is out there");
    assert!(thrown.landed && at.x > 200.0, "{at} {thrown:?}");
    assert!((at.y - -2000.0).abs() < 40.0, "in the ground, at {at}");

    // Nothing to attack or throw with.
    let enemy = dummy(&mut app, -45.0);
    app.world.get_mut::<Facing>(player).unwrap().dir = -1.0;
    press(&mut app, "mouse_left");
    throw(&mut app, Vec2::new(-300.0, STAND));
    frames(&mut app, 40);
    assert_eq!(hp(&app, enemy), 3.0);
    app.world.despawn(enemy);

    // It stays there, and walking over it puts it back in the hand.
    frames(&mut app, 400);
    assert_eq!(spear(&mut app).unwrap().0, at);
    hold(&mut app, &["d"], 100);
    assert!(spear(&mut app).is_none());
    let weapon = held_weapon(&app.world, player).expect("in the hand again");
    assert_eq!(app.world.get::<Collider>(weapon).unwrap().mask, ["Enemy"]);

    // And it works as before.
    frames(&mut app, 30);
    let x = app.world.get::<Transform>(player).unwrap().pos.x;
    let enemy = dummy(&mut app, x + 60.0);
    app.world.resource_mut::<RawInput>().mouse = Vec2::new(x + 60.0, STAND);
    press(&mut app, "mouse_left");
    frames(&mut app, 40);
    assert_eq!(hp(&app, enemy), 2.0);
}

#[test]
fn a_thrown_spear_hurts_one_enemy_once_and_drops_there() {
    let (mut app, _) = arena();
    let (first, behind) = (dummy(&mut app, 250.0), dummy(&mut app, 320.0));
    throw(&mut app, Vec2::new(250.0, STAND - 25.0));
    frames(&mut app, 120);
    assert_eq!((hp(&app, first), hp(&app, behind)), (2.0, 3.0));
    let (at, thrown) = spear(&mut app).unwrap();
    assert!(thrown.landed && (100.0..260.0).contains(&at.x), "{at}");
}

#[test]
fn a_thrown_spear_does_not_go_through_walls_and_falls_down_from_them() {
    for wall_x in [21.0, 150.0] {
        // touching the player's side, and further away
        let (mut app, _) = arena();
        solid(&mut app, Vec2::new(wall_x, STAND - 200.0), Vec2::new(10.0, 464.0));
        let enemy = dummy(&mut app, wall_x + 30.0);
        throw(&mut app, Vec2::new(400.0, STAND - 150.0));
        let mut furthest = f32::MIN;
        for _ in 0..150 {
            frames(&mut app, 1);
            furthest = furthest.max(spear(&mut app).map_or(f32::MIN, |s| s.0.x));
        }
        assert_eq!(hp(&app, enemy), 3.0);
        assert!(furthest < wall_x + 5.0, "it got to {furthest}, the wall is at {wall_x}");
        // It is on the ground on this side, or already picked up from there.
        assert!(spear(&mut app).is_none_or(|(at, t)| t.landed && at.y > -2040.0));
    }
}

#[test]
fn a_spear_that_falls_out_of_the_map_comes_back() {
    let (mut app, player) = arena();
    throw(&mut app, Vec2::new(1.0, -3000.0)); // up, and
    frames(&mut app, 30);
    let e = app.world.query_filtered::<Entity, With<Thrown>>().single(&app.world).unwrap();
    app.world.get_mut::<Transform>(e).unwrap().pos = Vec2::new(0.0, -20000.0); // falls for a long time
    frames(&mut app, 120);
    assert!(held_weapon(&app.world, player).is_none());
    frames(&mut app, 200);
    assert!(held_weapon(&app.world, player).is_some());
}

// ---- enemy AI -------------------------------------------------------------------

fn x(app: &App, e: Entity) -> f32 {
    app.world.get::<Transform>(e).unwrap().pos.x
}

fn mode(app: &App, e: Entity) -> Mode {
    app.world.get::<Brain>(e).unwrap().mode
}

#[test]
fn an_enemy_that_sees_the_player_walks_up_and_attacks_until_it_is_dead() {
    let (mut app, player) = arena();
    let e = enemy(&mut app, 300.0);
    let mut brain = app.world.get_mut::<Brain>(e).unwrap();
    (brain.wind_up, brain.rest) = (0.25, 1.1); // whatever red.yaml says
    frames(&mut app, 30);
    assert_eq!(mode(&app, e), Mode::Chase);
    assert!(x(&app, e) < 280.0 && region(&app, e).starts_with("red_run"));
    let mut lost = Vec::new(); // the frames in which the player loses hp
    for i in 0..900 {
        let before = hp(&app, player);
        frames(&mut app, 1);
        if hp(&app, player) < before {
            lost.push(i);
        }
    }
    assert_eq!(lost.len(), 6, "half a heart per attack: {lost:?}");
    assert!(lost[1] - lost[0] > 60, "it rests between attacks: {lost:?}");
    assert!(app.world.get_entity(player).is_err());
    assert_eq!(mode(&app, e), Mode::Idle, "nobody left to chase");
}

/// Both strike the player in the same tick.
fn both_attack(app: &mut App, enemies: [Entity; 2]) {
    for e in enemies {
        assert!(attack(&mut app.world, e));
    }
    frames(app, 40); // an attack takes 0.42 s
}

#[test]
fn two_enemies_at_once_hurt_only_once() {
    let (mut app, player) = arena();
    let enemies = [dummy(&mut app, -45.0), dummy(&mut app, 45.0)];
    app.world.get_mut::<Facing>(enemies[0]).unwrap().dir = 1.0; // the other looks left already
    frames(&mut app, 5);
    both_attack(&mut app, enemies);
    assert_eq!(hp(&app, player), 2.5);
    both_attack(&mut app, enemies);
    assert_eq!(hp(&app, player), 2.0, "the next attack hurts again");

    app.world.entity_mut(player).remove::<Iframes>();
    app.world.get_mut::<Health>(player).unwrap().hp = 3.0;
    both_attack(&mut app, enemies);
    assert_eq!(hp(&app, player), 2.0, "without Iframes both of them hurt");
}

#[test]
fn a_hit_makes_the_player_safe_only_for_a_moment() {
    let (mut app, player) = arena();
    let ticks = (app.world.get::<Iframes>(player).unwrap().time * 60.0).round() as u32;
    damage(&mut app.world, player, player, 1.0);
    frames(&mut app, ticks - 2);
    damage(&mut app.world, player, player, 1.0);
    assert_eq!(hp(&app, player), 2.0, "still safe");
    frames(&mut app, 4);
    damage(&mut app.world, player, player, 1.0);
    assert_eq!(hp(&app, player), 1.0, "not any more, and the hit before did not prolong it");
}

#[test]
fn stepping_back_in_time_avoids_the_attack() {
    let (mut app, player) = arena();
    let e = enemy(&mut app, 100.0);
    for _ in 0..120 {
        frames(&mut app, 1);
        if mode(&app, e) == Mode::WindUp {
            break;
        }
    }
    assert_eq!(mode(&app, e), Mode::WindUp);
    hold(&mut app, &["a"], 20);
    frames(&mut app, 25);
    assert_eq!(hp(&app, player), 3.0);
}

#[test]
fn an_enemy_does_not_see_through_walls_or_too_far() {
    let (mut app, _) = arena();
    solid(&mut app, Vec2::new(100.0, STAND), Vec2::new(10.0, 64.0));
    let (behind, far) = (enemy(&mut app, 200.0), enemy(&mut app, -360.0));
    frames(&mut app, 60);
    assert_eq!((mode(&app, behind), x(&app, behind)), (Mode::Idle, 200.0));
    assert_eq!((mode(&app, far), x(&app, far)), (Mode::Idle, -360.0));
}

#[test]
fn an_enemy_keeps_after_the_player_for_a_moment_when_it_cannot_see_it() {
    let (mut app, player) = arena();
    let e = enemy(&mut app, 300.0);
    frames(&mut app, 10);
    assert_eq!(mode(&app, e), Mode::Chase);
    put(&mut app, player, Vec2::new(-1500.0, STAND)); // far out of sight
    let memory = app.world.get::<Brain>(e).unwrap().memory;
    frames(&mut app, (memory * 60.0) as u32 - 5);
    assert_eq!(mode(&app, e), Mode::Chase, "it remembers");
    frames(&mut app, 10);
    assert_eq!(mode(&app, e), Mode::Idle, "and gives up");
}

// ---- jumping enemies --------------------------------------------------------------

fn at(app: &App, e: Entity) -> Vec2 {
    app.world.get::<Transform>(e).unwrap().pos
}

fn put(app: &mut App, e: Entity, to: Vec2) {
    app.world.get_mut::<Transform>(e).unwrap().pos = to;
}

/// Runs up to `n` frames until `done`; whether it came to that.
fn until(app: &mut App, n: u32, done: impl Fn(&App) -> bool) -> bool {
    (0..n).any(|_| {
        frames(app, 1);
        done(app)
    })
}

/// Two platforms 200 above the long floor, with a gap from x = 0 to `gap`: the
/// player on the left one, an enemy on the right one. Returns the enemy.
fn across_a_gap(app: &mut App, player: Entity, gap: f32) -> Entity {
    solid(app, Vec2::new(-200.0, -2190.0), Vec2::new(400.0, 20.0));
    solid(app, Vec2::new(gap + 200.0, -2190.0), Vec2::new(400.0, 20.0));
    put(app, player, Vec2::new(-60.0, STAND - 200.0));
    let e = enemy(app, gap + 150.0);
    put(app, e, Vec2::new(gap + 150.0, STAND - 200.0));
    frames(app, 1);
    e
}

#[test]
fn an_enemy_jumps_over_a_gap_to_the_player() {
    let (mut app, player) = arena();
    let e = across_a_gap(&mut app, player, 60.0);
    assert!(until(&mut app, 240, |app| mode(app, e) == Mode::Jump));
    assert!(at(&app, e).x < 75.0, "from the edge, not before: {}", at(&app, e));
    assert!(until(&mut app, 120, |app| mode(app, e) == Mode::WindUp), "it lands and attacks");
    let there = at(&app, e);
    assert!(there.x < 16.0 && (there.y - (STAND - 200.0)).abs() < 1.0, "{there}");
}

#[test]
fn an_enemy_does_not_jump_where_it_cannot_land() {
    let (mut app, player) = arena();
    let e = across_a_gap(&mut app, player, 130.0); // further than it can jump
    frames(&mut app, 240);
    let there = at(&app, e);
    assert_eq!(mode(&app, e), Mode::Chase, "it does see the player");
    assert!((130.0..145.0).contains(&there.x), "at the edge: {there}");
    assert!((there.y - (STAND - 200.0)).abs() < 1.0, "not down there: {there}");
}

/// A block 96 high on the long floor, from x = 100 to 300.
fn block(app: &mut App) {
    solid(app, Vec2::new(200.0, -2048.0), Vec2::new(200.0, 96.0));
}

#[test]
fn an_enemy_follows_the_player_onto_a_block_and_down_again() {
    let (mut app, player) = arena();
    block(&mut app);
    // Near the edge: from further back the block itself would hide the player.
    put(&mut app, player, Vec2::new(262.0, STAND - 96.0));
    let e = enemy(&mut app, 420.0);
    let as_high = |app: &App, up: f32| (at(app, e).y - (STAND - up)).abs() < 1.0;
    assert!(until(&mut app, 300, |app| mode(app, e) == Mode::WindUp), "never got there");
    assert!(as_high(&app, 96.0), "attacks from up there, not from below: {}", at(&app, e));

    put(&mut app, player, Vec2::new(0.0, STAND));
    assert!(until(&mut app, 400, |app| as_high(app, 0.0) && at(app, e).x < 100.0), "stays up");
}

#[test]
fn an_enemy_that_does_not_jump_stays_on_its_ledge() {
    let (mut app, player) = arena();
    block(&mut app);
    put(&mut app, player, Vec2::new(-120.0, STAND));
    let e = enemy(&mut app, 200.0);
    put(&mut app, e, Vec2::new(135.0, STAND - 96.0));
    app.world.get_mut::<Brain>(e).unwrap().jumps = false;
    assert!(until(&mut app, 60, |app| mode(app, e) == Mode::Chase), "it does see the player");
    frames(&mut app, 200);
    let there = at(&app, e);
    assert!((100.0..140.0).contains(&there.x) && (there.y - (STAND - 96.0)).abs() < 1.0, "{there}");
}

#[test]
fn a_spear_that_lands_where_the_player_does_not_fit_comes_back() {
    let (mut app, player) = arena();
    // A gap 50 high under a long ceiling, from x = 100 to 700: the player is 64 high.
    solid(&mut app, Vec2::new(400.0, -2060.0), Vec2::new(600.0, 20.0));
    app.world.get_mut::<Transform>(player).unwrap().pos.x = 40.0;
    frames(&mut app, 5);
    throw(&mut app, Vec2::new(400.0, STAND + 5.0));
    let mut furthest = f32::MIN;
    for _ in 0..90 {
        frames(&mut app, 1);
        if let Some((at, thrown)) = spear(&mut app) {
            assert!(!thrown.landed, "it stays at {at}");
            furthest = furthest.max(at.x);
        }
    }
    assert!(furthest > 200.0, "it did fly into the gap: {furthest}");
    assert!(held_weapon(&app.world, player).is_some());
}
