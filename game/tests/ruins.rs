//! levels/ruins.yaml, the big map, without a window: everyone stands where the
//! level put them, the first climb can be played with the real keys, and the
//! camera comes along.

use tinr_engine::prelude::*;
use tinr_game::{Enemy, GamePlugin, Player, StartLevel};

const WINDOW: Vec2 = Vec2::new(800.0, 600.0);

/// The game with this level, before its first tick.
fn load(level: &str) -> App {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins).add_plugin(GamePlugin);
    app.world.insert_resource(StartLevel(level.into()));
    app.world.resource_mut::<View>().size = WINDOW;
    app.startup();
    app
}

/// Holds exactly these keys for `frames` frames.
fn hold(app: &mut App, keys: &[&str], frames: u32) {
    for _ in 0..frames {
        let mut input = app.world.resource_mut::<RawInput>();
        let before = input.down.clone();
        input.down = keys.iter().map(|k| k.to_string()).collect();
        input.pressed = input.down.difference(&before).cloned().collect();
        app.frame(1.0 / 60.0);
    }
}

/// Where everyone who can stand is, and whether they do.
fn standing(app: &mut App) -> Vec<(Entity, Vec2, bool)> {
    let mut q = app.world.query::<(Entity, &Transform, &Grounded)>();
    q.iter(&app.world).map(|(e, t, g)| (e, t.pos, g.on_ground)).collect()
}

#[test]
fn everyone_stands_where_the_level_put_them() {
    let mut app = load("ruins");
    let before = standing(&mut app);
    assert!(before.len() > 30, "the player and a lot of enemies");
    hold(&mut app, &[], 60);
    for ((e, placed, _), (_, now, on_ground)) in before.into_iter().zip(standing(&mut app)) {
        let who = label(&app.world, e);
        // Falling: nothing under them. Moved: put inside a rock, which pushed them out.
        assert!(on_ground, "{who} from {placed} fell to {now}");
        assert!(now.distance(placed) < 8.0, "{who} from {placed} was pushed to {now}");
    }
}

/// Where the player's feet are.
fn feet(app: &mut App) -> Vec2 {
    let mut q = app.world.query_filtered::<&Transform, With<Player>>();
    q.single(&app.world).unwrap().pos + Vec2::new(0.0, 32.0)
}

/// Runs right to `x`, jumps, keeps going right, and must land `top` high.
fn jump_from(app: &mut App, x: f32, top: f32) {
    for _ in 0..180 {
        if feet(app).x >= x {
            break;
        }
        hold(app, &["d"], 1);
    }
    hold(app, &["d", "space"], 34);
    hold(app, &[], 40);
    let at = feet(app);
    assert!((at.y - top).abs() < 1.0, "jumped at x = {x}: feet at {at}, not {top} high");
}

#[test]
fn the_way_from_the_cliff_onto_the_mountain() {
    let mut app = load("ruins");
    hold(&mut app, &[], 60);
    let start = app.world.resource::<View>().center;
    assert_eq!(feet(&mut app).y, 232.0); // on the artist's cliff

    jump_from(&mut app, 450.0, 144.0); // a ledge on a pillar
    jump_from(&mut app, 650.0, 40.0);
    jump_from(&mut app, 770.0, -68.0);
    jump_from(&mut app, 890.0, -176.0); // the mountain's grass

    // The camera came along, and shows nothing left of the map.
    let looks_at = app.world.resource::<View>().center;
    assert_eq!(start.x, WINDOW.x / 2.0);
    assert!(looks_at.x > start.x + 300.0 && looks_at.y < start.y - 200.0, "{start} to {looks_at}");
    assert!(looks_at.distance(feet(&mut app)) < 250.0);
}

/// Kills the first enemy; returns how many there are after it.
fn enemies_after_a_kill(app: &mut App) -> (usize, usize) {
    let mut q = app.world.query_filtered::<Entity, With<Enemy>>();
    let enemies: Vec<Entity> = q.iter(&app.world).collect();
    fire(&mut app.world, GameEvent::new("Killed").on(enemies[0]));
    app.world.despawn(enemies[0]);
    (enemies.len(), q.iter(&app.world).count())
}

#[test]
fn an_enemy_comes_back_only_if_the_level_says_so() {
    let (before, after) = enemies_after_a_kill(&mut load("ruins"));
    assert_eq!(after, before - 1); // no Respawns: it stays dead

    let mut room = load("room");
    assert_eq!(enemies_after_a_kill(&mut room), (1, 1)); // a new one...
    let mut q = room.world.query_filtered::<&Transform, With<Enemy>>();
    assert_eq!(q.single(&room.world).unwrap().pos, Vec2::new(50.0, 100.0)); // ...in its place
    assert_eq!(enemies_after_a_kill(&mut room), (1, 1)); // and it comes back too
}
