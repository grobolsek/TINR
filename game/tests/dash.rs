//! Dashing, with the real keys and the player's own settings.

use tinr_engine::prelude::*;
use tinr_game::characters::dash::Dash;
use tinr_game::combat::health::damage;
use tinr_game::prelude::*;

/// The test room with only the player in it, standing on the floor and looking right.
fn play() -> (App, Entity) {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins).add_plugin(GamePlugin);
    app.world.insert_resource(StartLevel("room".into()));
    frames(&mut app, 1);
    let others: Vec<Entity> = app
        .world
        .query_filtered::<Entity, Or<(With<Enemy>, With<Circle>)>>()
        .iter(&app.world)
        .collect();
    for other in others {
        app.world.despawn(other);
    }
    frames(&mut app, 60);
    let player = app.world.query_filtered::<Entity, With<Player>>().single(&app.world).unwrap();
    (app, player)
}

fn frames(app: &mut App, n: u32) {
    for _ in 0..n {
        app.frame(1.0 / 60.0);
    }
}

/// Holds exactly these keys from now on.
fn hold(app: &mut App, keys: &[&str]) {
    app.world.resource_mut::<RawInput>().down = keys.iter().map(|k| k.to_string()).collect();
}

/// Presses a key for one frame, which is the first tick of what it does.
fn press(app: &mut App, key: &str) {
    app.world.resource_mut::<RawInput>().pressed.insert(key.into());
    app.frame(1.0 / 60.0);
    app.world.resource_mut::<RawInput>().pressed.clear();
}

fn pos(app: &App, e: Entity) -> Vec2 {
    app.world.get::<Transform>(e).unwrap().pos
}

fn vel(app: &App, e: Entity) -> Vec2 {
    app.world.get::<Velocity>(e).unwrap().v
}

/// How many ticks the player's dash takes, and how far it gets.
fn settings(app: &App, e: Entity) -> (u32, f32) {
    let dash = app.world.get::<Dash>(e).unwrap();
    ((dash.dash_time * 60.0).round() as u32, dash.dash_range)
}

#[test]
fn a_dash_gets_exactly_as_far_as_its_range_and_then_slows_down() {
    let (mut app, player) = play();
    let (ticks, range) = settings(&app, player);
    let start = pos(&app, player).x;
    press(&mut app, "leftshift");
    frames(&mut app, ticks - 1);
    let far = pos(&app, player).x - start;
    assert!((far - range).abs() < 0.5, "{far} instead of {range}");
    frames(&mut app, 1);
    let run_speed = app.world.get::<Runner>(player).unwrap().run_speed;
    assert!(vel(&app, player).x <= run_speed, "still {}", vel(&app, player).x);
}

#[test]
fn turning_halfway_does_not_bend_a_dash() {
    let (mut app, player) = play();
    let (ticks, range) = settings(&app, player);
    let start = pos(&app, player).x;
    press(&mut app, "leftshift");
    hold(&mut app, &["a"]);
    frames(&mut app, ticks - 1);
    let far = pos(&app, player).x - start;
    assert!((far - range).abs() < 0.5, "{far} instead of {range}");
}

#[test]
fn a_dash_asked_for_during_the_cooldown_is_forgotten() {
    let (mut app, player) = play();
    let cooldown = app.world.get::<Dash>(player).unwrap().dash_cooldown;
    press(&mut app, "leftshift");
    frames(&mut app, 60);
    let after = pos(&app, player).x;
    press(&mut app, "leftshift"); // too early
    frames(&mut app, (cooldown * 60.0) as u32);
    assert!((pos(&app, player).x - after).abs() < 0.5, "it dashed anyway");
    press(&mut app, "leftshift");
    assert!(vel(&app, player).x > 0.0, "the cooldown is over");
}

#[test]
fn a_dash_in_the_air_does_not_fall() {
    let (mut app, player) = play();
    let (ticks, _) = settings(&app, player);
    press(&mut app, "space");
    frames(&mut app, 29); // on the way down again
    assert!(vel(&app, player).y > 0.0);
    let before = pos(&app, player).y;
    press(&mut app, "leftshift");
    frames(&mut app, ticks - 1);
    let fell = pos(&app, player).y - before;
    assert!((0.0..10.0).contains(&fell), "fell {fell}"); // a tick of gravity, every tick
}

#[test]
fn nothing_hurts_during_a_dash_but_after_it_does() {
    let (mut app, player) = play();
    let (ticks, _) = settings(&app, player);
    let hp = |app: &App| app.world.get::<Health>(player).unwrap().hp;
    let full = hp(&app);
    press(&mut app, "leftshift");
    for tick in 1..=ticks {
        damage(&mut app.world, player, player, 1.0);
        assert_eq!(hp(&app), full, "hurt in tick {tick} of {ticks}");
        frames(&mut app, 1);
    }
    frames(&mut app, 1);
    damage(&mut app.world, player, player, 1.0);
    assert_eq!(hp(&app), full - 1.0, "the dash is over");
}

#[test]
fn a_jump_during_a_dash_still_counts() {
    let (mut app, player) = play();
    let before = pos(&app, player).y;
    press(&mut app, "leftshift");
    press(&mut app, "space");
    frames(&mut app, 10);
    assert!(before - pos(&app, player).y > 50.0, "{} up", before - pos(&app, player).y);
}
