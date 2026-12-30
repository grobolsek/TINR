//! data/constants/constants.yaml: the numbers in it are the ones the game uses.

use tinr_engine::prelude::*;
use tinr_engine::scene::level::check_all;
use tinr_game::prelude::*;

const FILE: &str = include_str!("../data/constants/constants.yaml");

/// The test room with `line` of the constants changed to `new`, not started yet.
fn game_with(line: &str, new: &str) -> App {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins).add_plugin(GamePlugin);
    assert_eq!(FILE.matches(line).count(), 1, "{line}");
    let changed = FILE.replace(line, new);
    app.world.resource_mut::<Assets>().add("constants/constants", &changed);
    app
}

/// How far up the player gets with one jump.
fn jump_height(mut app: App) -> f32 {
    for _ in 0..60 {
        app.frame(1.0 / 60.0);
    }
    let mut q = app.world.query_filtered::<Entity, With<Player>>();
    let player = q.single(&app.world).unwrap();
    let y = |app: &App| app.world.get::<Transform>(player).unwrap().pos.y;
    let (start, mut highest) = (y(&app), y(&app));
    app.world.get_mut::<Runner>(player).unwrap().jump_buffer_left = 0.1;
    for _ in 0..60 {
        app.frame(1.0 / 60.0);
        highest = highest.min(y(&app));
    }
    start - highest
}

#[test]
fn with_more_gravity_a_jump_is_lower() {
    let usual = jump_height(game_with("gravity: 1800", "gravity: 1800"));
    let heavy = jump_height(game_with("gravity: 1800", "gravity: 3600"));
    assert!((usual - 130.0).abs() < 2.0, "{usual}");
    assert!((heavy - usual / 2.0).abs() < 5.0, "{heavy} and {usual}");
}

#[test]
fn a_change_counts_as_soon_as_the_data_is_reloaded() {
    let mut app = game_with("gravity: 1800", "gravity: 1800");
    app.frame(1.0 / 60.0);
    assert_eq!(app.world.resource::<Gravity>().accel.y, 1800.0);
    let changed = FILE.replace("gravity: 1800", "gravity: 3600");
    app.world.resource_mut::<Assets>().add("constants/constants", &changed);
    fire(&mut app.world, GameEvent::new("DataReloaded"));
    assert_eq!(app.world.resource::<Gravity>().accel.y, 3600.0);
    let height = jump_height(app);
    assert!(height < 70.0, "{height}");
}

#[test]
fn a_mistake_in_the_constants_is_reported_at_its_line() {
    let line = |text: &str| 1 + FILE.lines().position(|l| l.contains(text)).unwrap();
    for (from, to, says) in [
        ("spacing: 40", "spacing: 0", "has to be above 0, got 0"),
        ("arm: 70", "arms: 70", "unknown field `arms`"),
        ("falling: 400", "falling: long", "invalid type"),
    ] {
        let errors = check_all(&mut game_with(from, to).world).1;
        let expected = format!("constants/constants.yaml:{}: ", line(from));
        assert_eq!(errors.len(), 1, "{errors:?}");
        let error = errors[0].to_string();
        assert!(error.starts_with(&expected) && error.contains(says), "{error}");
    }
}
