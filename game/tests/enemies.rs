//! The kinds of enemies, each with its own algorithm: the hunter finds its way with
//! A*, the thrower throws at where the player is going to be. (The red one, which
//! only has its state machine, is in combat.rs.)

use tinr_engine::prelude::*;
use tinr_game::ai::pathfinding::follow::Pathfinder;
use tinr_game::ai::pathfinding::way_map::{Step, WayMaps};
use tinr_game::combat::attacks::throwing::flight::Thrown;
use tinr_game::prelude::*;

/// The y at which a character (64 high) stands on the long floor.
const FLOOR: f32 = -2032.0;

/// The test room without its characters, and far above it a long floor, from
/// x = -1000 to 1000.
fn arena() -> App {
    arena_at(60)
}

/// The same with another number of ticks per second. A frame stays 1/60 s.
fn arena_at(hz: u32) -> App {
    let mut app = App::new(hz);
    app.add_plugin(DefaultPlugins).add_plugin(GamePlugin);
    app.frame(1.0 / 60.0);
    let mut q = app.world.query_filtered::<Entity, Or<(With<Player>, With<Enemy>)>>();
    for e in q.iter(&app.world).collect::<Vec<_>>() {
        app.world.despawn(e);
    }
    solid(&mut app, [-1000.0, 1000.0], 0.0, 20.0);
    app
}

/// A box over these x, with its top `up` above the long floor.
fn solid(app: &mut App, [left, right]: [f32; 2], up: f32, height: f32) {
    let at = Vec2::new((left + right) / 2.0, FLOOR + 32.0 - up + height / 2.0);
    let collider = Collider::rect(right - left, height).with_layer("World");
    app.world.spawn((Transform::from_pos(at), collider, Body::fixed()));
    app.world.resource_mut::<WayMaps>().clear(); // the ground is another now
}

/// A character standing `up` above the long floor.
fn put(app: &mut App, who: &str, x: f32, up: f32) -> Entity {
    spawn_prefab(&mut app.world, who, Some(Vec2::new(x, FLOOR - up))).unwrap()
}

fn at(app: &App, e: Entity) -> Vec2 {
    app.world.get::<Transform>(e).unwrap().pos
}

fn mode(app: &App, e: Entity) -> Mode {
    app.world.get::<Brain>(e).unwrap().mode
}

fn hp(app: &App, e: Entity) -> f32 {
    app.world.get::<Health>(e).map_or(0.0, |h| h.hp)
}

/// Holds these keys for up to `n` frames, until `done`; whether it came to that.
fn until(app: &mut App, keys: &[&str], n: u32, done: impl Fn(&App) -> bool) -> bool {
    app.world.resource_mut::<RawInput>().down = keys.iter().map(|k| k.to_string()).collect();
    (0..n).any(|_| {
        app.frame(1.0 / 60.0);
        done(app)
    })
}

// ---- the hunter: A* ---------------------------------------------------------------

/// Ledges like stairs with gaps between them, 100 higher each; the third is 300 up.
fn ledges(app: &mut App) {
    solid(app, [100.0, 200.0], 100.0, 28.0);
    solid(app, [250.0, 350.0], 200.0, 28.0);
    solid(app, [100.0, 200.0], 300.0, 28.0);
}

#[test]
fn a_hunter_gets_to_a_ledge_three_jumps_up() {
    let mut app = arena();
    ledges(&mut app);
    let player = put(&mut app, "player", 120.0, 300.0);
    let hunter = put(&mut app, "enemies/hunter", 400.0, 0.0);
    // It has seen the player a moment ago.
    app.world.get_mut::<Brain>(hunter).unwrap().remembers = 15.0;
    let there = |app: &App| at(app, hunter).distance(at(app, player)) < 60.0;
    assert!(until(&mut app, &[], 600, there), "it is at {}", at(&app, hunter));
    assert!(until(&mut app, &[], 120, |app| hp(app, player) < 3.0), "and attacks");
}

#[test]
fn the_red_one_does_not_get_there() {
    let mut app = arena();
    ledges(&mut app);
    put(&mut app, "player", 120.0, 300.0);
    let red = put(&mut app, "enemies/red", 400.0, 0.0);
    app.world.get_mut::<Brain>(red).unwrap().remembers = 15.0;
    until(&mut app, &[], 600, |_| false);
    assert!(at(&app, red).y > FLOOR - 250.0, "that is what the hunter is for");
}

#[test]
fn a_hunter_goes_away_from_the_player_if_that_is_the_way() {
    let mut app = arena();
    // The player is behind a wall that is too high; the way over it begins at a ledge
    // on the other side of the hunter.
    solid(&mut app, [-20.0, 0.0], 220.0, 220.0);
    solid(&mut app, [200.0, 300.0], 100.0, 28.0);
    solid(&mut app, [40.0, 140.0], 200.0, 28.0);
    let player = put(&mut app, "player", -100.0, 0.0);
    let hunter = put(&mut app, "enemies/hunter", 60.0, 0.0);
    // With a second jump in the air it would get over the wall right here.
    app.world.get_mut::<Runner>(hunter).unwrap().air_jumps = 0;
    app.world.get_mut::<Brain>(hunter).unwrap().remembers = 15.0;
    let mut furthest = f32::MIN;
    for _ in 0..600 {
        app.frame(1.0 / 60.0);
        furthest = furthest.max(at(&app, hunter).x);
        if hp(&app, player) < 3.0 {
            break;
        }
    }
    assert!(furthest > 180.0, "first to the ledge at x = 200: {furthest}");
    assert!(at(&app, hunter).x < 0.0, "then over the wall: {}", at(&app, hunter));
}

#[test]
fn a_hunter_waits_where_there_is_only_room_for_the_player() {
    let mut app = arena();
    // The player is on a pillar, a short way from a ledge of the same height.
    solid(&mut app, [100.0, 300.0], 100.0, 28.0);
    solid(&mut app, [350.0, 380.0], 100.0, 28.0);
    let player = put(&mut app, "player", 365.0, 100.0);
    let hunter = put(&mut app, "enemies/hunter", 120.0, 100.0);
    until(&mut app, &[], 240, |_| false);
    let place = at(&app, hunter);
    assert!(place.x > 260.0 && place.x < 316.0, "it has come as near as it can: {place}");
    assert!((place.y - at(&app, player).y).abs() < 2.0, "and did not fall in the gap: {place}");
}

/// The graph is made from imagined jumps. This makes every one of them for real, also
/// with longer and shorter ticks than usual.
#[test]
fn every_move_in_the_graph_works_in_the_game() {
    for hz in [30, 45, 60, 90, 144] {
        let mut app = arena_at(hz);
        ledges(&mut app);
        solid(&mut app, [-200.0, -180.0], 60.0, 60.0); // a step to get over...
        solid(&mut app, [-160.0, -60.0], 110.0, 20.0); // ...and something to hit the head on
        let tried = try_every_move(app, hz);
        assert!(tried > 60, "only {tried}");
    }
}

/// It looks for ground up to 256 to the side. The low ledge is 254 from a spot on the
/// high one, and right over its end begins another one, 260 away: one lands on that.
#[test]
fn a_ledge_at_the_end_of_its_reach_is_in_the_way() {
    let mut app = arena();
    solid(&mut app, [0.0, 270.0], 300.0, 28.0);
    solid(&mut app, [291.4, 379.4], 60.0, 28.0);
    solid(&mut app, [301.4, 389.4], 200.0, 28.0);
    try_every_move(app, 60);
}

/// Every move near the middle of the floor; how many those are.
fn try_every_move(mut app: App, hz: u32) -> u32 {
    let hunter = put(&mut app, "enemies/hunter", 0.0, 0.0);
    app.world.entity_mut(hunter).remove::<Brain>(); // only its legs
    app.frame(1.0 / 30.0); // at least one tick
    let map = app.world.resource::<WayMaps>().all()[0].clone();

    let mut tried = 0;
    for (from, moves) in map.spots.iter().zip(&map.moves) {
        // The ends of the long floor are all the same: only what is near the ledges.
        for m in moves.iter().filter(|_| (from.y - FLOOR).abs() < 400.0 && from.x.abs() < 450.0) {
            let to = map.spots[m.to];
            app.world.get_mut::<Transform>(hunter).unwrap().pos = *from;
            app.world.get_mut::<Velocity>(hunter).unwrap().v = Vec2::ZERO;
            app.world.get_mut::<Intent>(hunter).unwrap().dir = Vec2::ZERO;
            app.world.get_mut::<Pathfinder>(hunter).unwrap().goal = None;
            app.frame(1.0 / 30.0); // now everybody knows that it is here
            let mut finder = app.world.get_mut::<Pathfinder>(hunter).unwrap();
            finder.goal = Some(to);
            finder.way = vec![Step { from: *from, to, jump: m.jump }];
            finder.plan_in = 100.0; // this step and no other
            let there = |app: &App| at(app, hunter).distance(to) < 7.0;
            let frames = m.ticks * 60 / hz + 20;
            assert!(until(&mut app, &[], frames, there), "{hz} Hz, from {from} to {to}: {m:?}");
            tried += 1;
        }
    }
    tried
}

// ---- the thrower: aiming ahead ------------------------------------------------------

/// The sword that is out of its hand.
fn sword(app: &mut App) -> Option<(Entity, Thrown)> {
    let mut q = app.world.query::<(Entity, &Thrown)>();
    q.iter(&app.world).next().map(|(e, t)| (e, t.clone()))
}

#[test]
fn every_enemy_takes_half_a_heart() {
    let mut app = arena();
    for who in ["enemies/red", "enemies/hunter", "enemies/thrower"] {
        let enemy = put(&mut app, who, 0.0, 0.0);
        let sword = held_weapon(&app.world, enemy).unwrap();
        assert_eq!(app.world.get::<Weapon>(sword).unwrap().damage, 0.5, "{who}");
    }
}

#[test]
fn a_thrower_hits_a_player_that_keeps_running() {
    for hz in [30, 60, 144] {
        for (keys, x) in [(["d"], -300.0), (["a"], -100.0)] {
            // Towards it, and away from it.
            let mut app = arena_at(hz);
            let player = put(&mut app, "player", x, 0.0);
            put(&mut app, "enemies/thrower", 50.0, 0.0);
            let hit = until(&mut app, &keys, 150, |app| hp(app, player) < 3.0);
            assert!(hit, "{hz} Hz, running {keys:?}, the player got to {}", at(&app, player));
        }
    }
}

#[test]
fn it_throws_its_own_sword_and_has_to_get_it_back() {
    let mut app = arena();
    let player = put(&mut app, "player", -300.0, 0.0);
    let thrower = put(&mut app, "enemies/thrower", 0.0, 0.0);
    let its_sword = held_weapon(&app.world, thrower).unwrap();
    assert!(until(&mut app, &[], 120, |app| held_weapon(&app.world, thrower).is_none()));
    assert_eq!(sword(&mut app).unwrap().0, its_sword, "not a copy");

    // It goes there, although that is towards the player, and has it in its hand again.
    assert!(until(&mut app, &[], 60, |app| mode(app, thrower) == Mode::Fetch));
    let back = |app: &App| held_weapon(&app.world, thrower) == Some(its_sword);
    assert!(until(&mut app, &[], 400, back), "it is at {}", at(&app, thrower));
    assert!(at(&app, thrower).x < -100.0, "it went there: {}", at(&app, thrower));
    assert!(sword(&mut app).is_none());
    assert_eq!(hp(&app, player), 2.5);
}

#[test]
fn a_thrower_does_not_throw_if_something_is_in_the_way() {
    // From here it throws at once...
    let mut app = arena();
    put(&mut app, "player", -330.0, 0.0);
    let thrower = put(&mut app, "enemies/thrower", 60.0, 0.0);
    until(&mut app, &[], 10, |_| false);
    assert_eq!(mode(&app, thrower), Mode::WindUp);

    // ...but not with this in between: it sees the player under it, but a throw that
    // far goes up a bit first. So it goes nearer, to where nothing is in the way.
    let mut app = arena();
    solid(&mut app, [-150.0, -120.0], 65.0, 20.0);
    let player = put(&mut app, "player", -330.0, 0.0);
    let thrower = put(&mut app, "enemies/thrower", 60.0, 0.0);
    until(&mut app, &[], 10, |_| false);
    assert_eq!(mode(&app, thrower), Mode::Chase);
    assert!(until(&mut app, &[], 300, |app| hp(app, player) < 3.0), "{}", at(&app, thrower));
}

#[test]
fn a_thrower_does_not_throw_at_a_player_that_got_out_of_range() {
    // Near enough when the wind-up begins, too far away when it ends.
    let mut app = arena();
    let player = put(&mut app, "player", 40.0, 0.0);
    let thrower = put(&mut app, "enemies/thrower", -360.0, 0.0);
    // Its own speed, not the one in items/sword.yaml: how far is too far depends on it.
    let sword = held_weapon(&app.world, thrower).unwrap();
    app.world.get_mut::<Weapon>(sword).unwrap().throw_speed = 800.0;
    assert!(until(&mut app, &["d"], 10, |app| mode(app, thrower) == Mode::WindUp));
    let thrown = |app: &App| held_weapon(&app.world, thrower).is_none();
    assert!(!until(&mut app, &["d"], 50, thrown), "the player is at {}", at(&app, player));

    // It goes after the player instead, and the throw it makes then hits.
    assert!(until(&mut app, &["d"], 400, thrown), "it is at {}", at(&app, thrower));
    assert!(until(&mut app, &["d"], 90, |app| hp(app, player) < 3.0));
}

#[test]
fn a_thrower_stops_its_throw_if_the_player_is_gone() {
    let mut app = arena();
    let player = put(&mut app, "player", -300.0, 0.0);
    let thrower = put(&mut app, "enemies/thrower", 0.0, 0.0);
    let throws = |app: &App| app.world.get::<Animator>(thrower).unwrap().playing == "throw";
    assert!(until(&mut app, &[], 60, throws));
    app.world.despawn(player); // the sword is still in its hand
    let thrown = |app: &App| held_weapon(&app.world, thrower).is_none();
    assert!(!until(&mut app, &[], 60, thrown));
    assert!(!throws(&app));
}

#[test]
fn the_sword_of_a_dead_thrower_is_gone() {
    let mut app = arena();
    put(&mut app, "player", -300.0, 0.0);
    let thrower = put(&mut app, "enemies/thrower", 0.0, 0.0);
    assert!(until(&mut app, &[], 120, |app| held_weapon(&app.world, thrower).is_none()));
    app.world.despawn(thrower);
    until(&mut app, &[], 200, |_| false);
    assert!(sword(&mut app).is_none());
}
