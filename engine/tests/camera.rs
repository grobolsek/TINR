//! What the window shows: the camera, parallax, and pictures that fill any size.

use tinr_engine::graphics::sprite::{Piece, slice_axis};
use tinr_engine::physics::collision::collider::ColliderShape;
use tinr_engine::prelude::*;

const WINDOW: Vec2 = Vec2::new(800.0, 600.0);

/// An App with a player at (1000, 0), a window of 800x600 and this camera.
fn app_with(camera: Option<Camera>) -> (App, Entity) {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins);
    app.world.resource_mut::<View>().size = WINDOW;
    let player = app.world.spawn((Transform::at(1000.0, 0.0), PlayerControlled)).id();
    if let Some(camera) = camera {
        app.world.spawn(camera);
    }
    (app, player)
}

fn move_to(app: &mut App, player: Entity, x: f32, y: f32) {
    app.world.get_mut::<Transform>(player).unwrap().pos = Vec2::new(x, y);
}

/// Runs `n` frames of 1/60 s; returns where the window looks after them.
fn look(app: &mut App, n: u32) -> Vec2 {
    for _ in 0..n {
        app.frame(1.0 / 60.0);
    }
    app.world.resource::<View>().center
}

#[test]
fn without_a_camera_the_window_shows_the_middle_of_the_world() {
    let (mut app, _) = app_with(None);
    assert_eq!(look(&mut app, 10), Vec2::ZERO);
}

#[test]
fn the_camera_starts_at_the_player_and_catches_up_with_it() {
    let offset = Vec2::new(0.0, -40.0);
    let (mut app, player) = app_with(Some(Camera { offset, ..Default::default() }));
    assert_eq!(look(&mut app, 1), Vec2::new(1000.0, -40.0)); // no gliding in from (0, 0)

    move_to(&mut app, player, 1200.0, 0.0);
    let soon = look(&mut app, 6).x;
    assert!(soon > 1010.0 && soon < 1190.0, "on its way, at {soon}");
    let later = look(&mut app, 180);
    assert!(later.distance(Vec2::new(1200.0, -40.0)) < 0.5, "there, at {later}");
}

#[test]
fn inside_the_dead_zone_the_camera_does_not_move() {
    let dead_zone = Vec2::new(100.0, 200.0);
    let (mut app, player) = app_with(Some(Camera { dead_zone, ..Default::default() }));
    look(&mut app, 1);
    move_to(&mut app, player, 1049.0, -99.0); // a jump, and a few steps
    assert_eq!(look(&mut app, 30), Vec2::new(1000.0, 0.0));
    move_to(&mut app, player, 1150.0, 0.0); // 100 past the edge of the zone
    let at = look(&mut app, 300);
    assert!(at.distance(Vec2::new(1100.0, 0.0)) < 0.5, "at {at}");
}

#[test]
fn the_window_never_shows_what_is_outside_the_bounds() {
    let bounds = Some([0.0, -500.0, 2000.0, 500.0]);
    let (mut app, player) = app_with(Some(Camera { bounds, ..Default::default() }));
    move_to(&mut app, player, 10.0, 490.0); // in the bottom left corner
    assert_eq!(look(&mut app, 300), Vec2::new(400.0, 200.0)); // half a window from both edges

    // A window bigger than the bounds shows their middle, whatever the player does.
    app.world.resource_mut::<View>().size = Vec2::new(3000.0, 600.0);
    assert_eq!(look(&mut app, 1).x, 1000.0);
}

#[test]
fn the_camera_is_as_quick_at_any_frame_rate() {
    let start = Some(Vec2::ZERO);
    let camera = Camera { at: start, ..Default::default() };
    let (mut slow, mut fast) = (camera.clone(), camera);
    let player = Vec2::new(300.0, 0.0);
    for _ in 0..30 {
        slow.follow(player, WINDOW, 1.0 / 30.0);
    }
    for _ in 0..144 {
        fast.follow(player, WINDOW, 1.0 / 144.0);
    }
    let (slow, fast) = (slow.at.unwrap(), fast.at.unwrap());
    assert!(slow.distance(fast) < 0.1, "{slow} and {fast} after the same second");
}

#[test]
fn far_things_move_less() {
    let view = View { center: Vec2::new(500.0, 0.0), size: WINDOW };
    let tower = Vec2::new(700.0, 100.0);
    assert_eq!(view.project(tower, 1.0), Vec2::new(200.0, 100.0));
    assert_eq!(view.project(tower, 0.5), Vec2::new(100.0, 50.0));
    assert_eq!(view.project(tower, 0.0), Vec2::ZERO); // the sky: always there
    // Seen in the middle when the camera is at its position, near or far.
    assert_eq!(View { center: tower, ..view }.project(tower, 0.3), Vec2::ZERO);
}

#[test]
fn a_sliced_picture_repeats_its_middle_and_keeps_its_borders() {
    let piece = |from, len, at| Piece { from, len, at };
    // 10 pixels, borders of 2 and 3: the 5 between them repeat; the last one is cut.
    let pieces = slice_axis(10.0, 2.0, 3.0, 17.0);
    let expected = [
        piece(0., 2., 0.),
        piece(2., 5., 2.),
        piece(2., 5., 7.),
        piece(2., 2., 12.),
        piece(7., 3., 14.),
    ];
    assert_eq!(pieces, expected);
    // Smaller than its borders: the first one (a ground's moss) is what is left.
    assert_eq!(slice_axis(10.0, 2.0, 3.0, 1.0), [piece(0., 1., 0.)]);
    // Without borders everything repeats.
    assert_eq!(slice_axis(4.0, 0.0, 0.0, 6.0), [piece(0., 4., 0.), piece(0., 2., 4.)]);
}

// ---- in data --------------------------------------------------------------------

const WALL: &str = "\
components:
  Collider: {shape: rect, size: [10, 10], layer: World}
  Sprite: {size: [10, 10], color: [1, 2, 3]}
";

fn app_with_level(level: &str) -> App {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins);
    let mut assets = app.world.resource_mut::<Assets>();
    assets.add("prefabs/wall", WALL);
    assets.add("prefabs/player", "components:\n  Transform: {}\n");
    assets.add("levels/test", level);
    app
}

#[test]
fn a_size_in_a_level_is_the_size_of_what_you_see_and_what_you_hit() {
    let level = "\
spawns:
  - {prefab: wall, at: [5, 5], size: [300, 40]}
  - {prefab: wall, size: [300, 40], components: {Sprite: {color: [9, 9, 9]}, Collider: {size: [280, 40]}}}
";
    let mut app = app_with_level(level);
    let walls = load_level(&mut app.world, "test").unwrap();
    let look = |e: Entity| {
        let ColliderShape::Rect { half_size } = app.world.get::<Collider>(e).unwrap().shape else {
            panic!("not a rect");
        };
        let sprite = app.world.get::<Sprite>(e).unwrap();
        (half_size * 2.0, sprite.size, sprite.color)
    };
    let size = Vec2::new(300.0, 40.0);
    assert_eq!(look(walls[0]), (size, size, [1, 2, 3]));
    // What `components` says wins, and the rest of both is kept.
    assert_eq!(look(walls[1]), (Vec2::new(280.0, 40.0), size, [9, 9, 9]));
}

#[test]
fn a_size_that_makes_no_sense_is_reported_at_its_line() {
    let error = |line: &str| {
        let mut app = app_with_level(&format!("spawns:\n  - {{prefab: wall}}\n  - {line}\n"));
        load_level(&mut app.world, "test").unwrap_err().to_string()
    };
    let nothing_to_size = error("{prefab: player, size: [5, 5]}");
    assert_eq!(nothing_to_size, "levels/test.yaml:3: size: 'player' has no Sprite and no Collider");
    assert!(error("{prefab: wall, size: [5]}").starts_with("levels/test.yaml:3: "));
}
