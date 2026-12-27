//! Hitboxes: shapes, the separating axis test, sweep and prune, and the collide
//! system (push out, bounce, Hit and HitEnd).

use std::f32::consts::FRAC_PI_4;

use tinr_engine::physics::collision::broad_phase::{Aabb, BroadPhase};
use tinr_engine::physics::collision::collider::{WorldCircle, WorldPlane, WorldRect, WorldShape};
use tinr_engine::physics::collision::sat::contact;
use tinr_engine::prelude::*;

fn circle(x: f32, y: f32, radius: f32) -> WorldShape {
    WorldShape::Circle(WorldCircle { center: Vec2::new(x, y), radius })
}

/// A box of `w` x `h` at (x, y), turned by `rot` radians.
fn rect(x: f32, y: f32, w: f32, h: f32, rot: f32) -> WorldShape {
    let axis = Vec2::from_angle(rot);
    WorldShape::Rect(WorldRect {
        center: Vec2::new(x, y),
        half_size: Vec2::new(w, h) / 2.0,
        axes: [axis, axis.perp()],
    })
}

/// A floor at y = 0 (y points down, so its normal points up).
fn floor() -> WorldShape {
    WorldShape::Plane(WorldPlane { point: Vec2::ZERO, normal: Vec2::NEG_Y })
}

fn close(a: Vec2, b: Vec2) -> bool {
    a.distance(b) < 1e-3
}

// ---- the separating axis test --------------------------------------------

#[test]
fn two_circles_have_a_direction_and_a_depth() {
    let c = contact(&circle(0.0, 0.0, 10.0), &circle(15.0, 0.0, 10.0)).unwrap();
    assert_eq!((c.normal, c.depth), (Vec2::X, 5.0));
    assert_eq!(contact(&circle(0.0, 0.0, 10.0), &circle(25.0, 0.0, 10.0)), None);
}

#[test]
fn a_circle_just_off_a_corner_does_not_touch() {
    let square = rect(0.0, 0.0, 20.0, 20.0, 0.0);
    // Overlaps on x and on y, but the corner (10, 10) is 5.66 away: no contact.
    assert_eq!(contact(&circle(14.0, 14.0, 5.0), &square), None);
    // A little closer it does touch, and is pushed diagonally off the corner.
    let c = contact(&circle(13.0, 13.0, 5.0), &square).unwrap();
    assert!(close(c.normal, Vec2::new(-1.0, -1.0).normalize()));
    assert!((c.depth - (5.0 - 18f32.sqrt())).abs() < 1e-4);
}

#[test]
fn the_contact_seen_from_the_other_side_points_the_other_way() {
    let (ball, square) = (circle(0.0, -14.0, 5.0), rect(0.0, 0.0, 100.0, 20.0, 0.0));
    let from_ball = contact(&ball, &square).unwrap();
    let from_box = contact(&square, &ball).unwrap();
    assert_eq!((from_ball.normal, from_ball.depth), (Vec2::Y, 1.0));
    assert_eq!((from_box.normal, from_box.depth), (Vec2::NEG_Y, 1.0));
}

#[test]
fn a_turned_box_uses_its_own_axes() {
    let square = rect(0.0, 0.0, 20.0, 20.0, 0.0);
    // A diamond (turned 45 degrees) whose left tip reaches 0.14 into the square.
    let c = contact(&square, &rect(24.0, 0.0, 20.0, 20.0, FRAC_PI_4)).unwrap();
    assert!(close(c.normal, Vec2::X));
    assert!((c.depth - (10.0 + 200f32.sqrt() - 24.0)).abs() < 1e-4);
    // Diagonally off the square's corner: the bounding boxes overlap, the
    // shapes do not.
    let diamond = rect(20.0, 20.0, 20.0, 20.0, FRAC_PI_4);
    assert!(Aabb::of(&square).unwrap().overlaps(&Aabb::of(&diamond).unwrap()));
    assert_eq!(contact(&square, &diamond), None);
}

#[test]
fn shapes_against_a_plane() {
    // A circle whose centre is 3 above the floor sinks 2 into it.
    let c = contact(&circle(0.0, -3.0, 5.0), &floor()).unwrap();
    assert_eq!((c.normal, c.depth, c.point), (Vec2::Y, 2.0, Vec2::new(0.0, 2.0)));
    // A diamond standing on one corner: that corner is the contact point.
    let c = contact(&rect(0.0, -12.0, 20.0, 20.0, FRAC_PI_4), &floor()).unwrap();
    assert!((c.depth - (200f32.sqrt() - 12.0)).abs() < 1e-4);
    assert!(close(c.point, Vec2::new(0.0, 200f32.sqrt() - 12.0)));
    // High enough above it: nothing.
    assert_eq!(contact(&circle(0.0, -6.0, 5.0), &floor()), None);
}

#[test]
fn a_turned_box_has_a_bigger_bounding_box() {
    let aabb = Aabb::of(&rect(0.0, 0.0, 20.0, 20.0, FRAC_PI_4)).unwrap();
    assert!(close(aabb.max, Vec2::splat(200f32.sqrt())));
    assert_eq!(Aabb::of(&floor()), None); // a plane has none
}

// ---- sweep and prune ------------------------------------------------------

#[test]
fn sweep_and_prune_pairs_only_what_overlaps() {
    let mut world = World::new();
    let [a, b, far, plane] = [(); 4].map(|_| world.spawn_empty().id());
    let square = |x: f32, y: f32| Aabb::of(&rect(x, y, 20.0, 20.0, 0.0)).unwrap();

    let mut broad = BroadPhase::default();
    // Inserted out of order on purpose: the result must not depend on it.
    broad.insert(far, Seq(3), square(500.0, 0.0));
    broad.insert(b, Seq(2), square(15.0, 5.0));
    broad.insert(a, Seq(1), square(0.0, 0.0));
    broad.insert_plane(plane, Seq(4));

    // a-b overlap; far overlaps nothing; the plane pairs with every box.
    assert_eq!(broad.pairs(), [(a, b), (a, plane), (b, plane), (far, plane)]);
}

#[test]
fn layers_and_masks_choose_what_touches_what() {
    let rocket = Collider::circle(5.0).with_layer("Projectile").with_mask(&["Enemy", "Wall"]);
    let enemy = Collider::rect(22.0, 22.0).with_layer("Enemy");
    let player = Collider::circle(12.0).with_layer("Player");
    assert!(rocket.touches(&enemy));
    assert!(!rocket.touches(&player));
}

// ---- the collide system ---------------------------------------------------

#[derive(Resource, Default)]
struct Seen(Vec<String>);

/// Writes "Hit ball#.. wall#.." into Seen for every event with one of these names.
fn record(app: &mut App, names: &[&'static str]) {
    app.world.init_resource::<Seen>();
    let mut bus = app.world.resource_mut::<EventBus>();
    for &name in names {
        bus.observe(name, move |world, ev| {
            let other = ev.get("other").as_entity().unwrap();
            let line =
                format!("{name} {} {}", label(world, ev.target.unwrap()), label(world, other));
            world.resource_mut::<Seen>().0.push(line);
        });
    }
}

fn app() -> App {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins);
    app
}

fn ticks(app: &mut App, n: u32) {
    for _ in 0..n {
        app.tick();
    }
}

#[test]
fn a_mover_stops_at_a_wall_and_hits_it_once() {
    let mut app = app();
    record(&mut app, &["Hit", "HitEnd"]);
    let ball = (Name::new("ball"), Transform::at(0.0, 0.0), Velocity::new(120.0, 0.0));
    let ball = app.world.spawn((ball, Collider::circle(10.0), Body::dynamic(1.0))).id();
    let wall = (Name::new("wall"), Transform::at(60.0, 0.0), Collider::rect(20.0, 200.0));
    let wall = app.world.spawn((wall, Body::fixed())).id();

    ticks(&mut app, 60);
    // It rests against the wall's left side, 60 - 10 - 10 = 40, and has stopped.
    assert!((app.world.get::<Transform>(ball).unwrap().pos.x - 40.0).abs() < 1e-3);
    assert_eq!(app.world.get::<Velocity>(ball).unwrap().v, Vec2::ZERO);

    // Moving away ends the contact.
    app.world.get_mut::<Velocity>(ball).unwrap().v = Vec2::new(-60.0, 0.0);
    ticks(&mut app, 5);
    let (b, w) = (format!("ball#{ball}"), format!("wall#{wall}"));
    let expected = [
        format!("Hit {b} {w}"),
        format!("Hit {w} {b}"),
        format!("HitEnd {b} {w}"),
        format!("HitEnd {w} {b}"),
    ];
    assert_eq!(app.world.resource::<Seen>().0, expected);
}

#[test]
fn a_bouncy_ball_comes_back_off_a_wall() {
    let mut app = app();
    let ball = (Transform::at(0.0, 0.0), Velocity::new(120.0, 30.0), Collider::circle(10.0));
    let ball = app.world.spawn((ball, Body::dynamic(1.0).with_restitution(1.0))).id();
    app.world.spawn((Transform::at(60.0, 0.0), Collider::rect(20.0, 400.0), Body::fixed()));

    ticks(&mut app, 30);
    // The speed into the wall is turned around; the speed along it is kept.
    assert_eq!(app.world.get::<Velocity>(ball).unwrap().v, Vec2::new(-120.0, 30.0));
}

#[test]
fn equal_balls_meeting_head_on_swap_speeds() {
    let mut app = app();
    let bouncy = || Body::dynamic(1.0).with_restitution(1.0);
    let a = (Transform::at(-30.0, 0.0), Velocity::new(60.0, 0.0), Collider::circle(10.0));
    let a = app.world.spawn((a, bouncy())).id();
    let b = (Transform::at(30.0, 0.0), Velocity::new(-60.0, 0.0), Collider::circle(10.0));
    let b = app.world.spawn((b, bouncy())).id();

    ticks(&mut app, 30);
    let v = |e: Entity| app.world.get::<Velocity>(e).unwrap().v;
    assert_eq!((v(a), v(b)), (Vec2::new(-60.0, 0.0), Vec2::new(60.0, 0.0)));
}

#[test]
fn two_movers_push_each_other_apart_equally() {
    let mut app = app();
    let a = app.world.spawn((Transform::at(0.0, 0.0), Collider::circle(10.0), Body::dynamic(1.0)));
    let a = a.id();
    let b = (Transform::at(15.0, 0.0), Collider::circle(10.0), Body::dynamic(1.0));
    let b = app.world.spawn(b).id();

    app.tick(); // 5 deep: each moves 2.5
    let x = |e: Entity| app.world.get::<Transform>(e).unwrap().pos.x;
    assert_eq!((x(a), x(b)), (-2.5, 17.5));
}

#[test]
fn a_heavier_body_is_pushed_less() {
    let mut app = app();
    let light = (Transform::at(0.0, 0.0), Collider::circle(10.0), Body::dynamic(1.0));
    let light = app.world.spawn(light).id();
    let heavy = (Transform::at(15.0, 0.0), Collider::circle(10.0), Body::dynamic(4.0));
    let heavy = app.world.spawn(heavy).id();

    app.tick(); // 5 deep: shared 4 : 1
    let x = |e: Entity| app.world.get::<Transform>(e).unwrap().pos.x;
    assert_eq!((x(light), x(heavy)), (-4.0, 16.0));
}

#[test]
fn a_ball_rests_on_a_plane() {
    let mut app = app();
    let ball = (Transform::at(0.0, -20.0), Velocity::new(0.0, 120.0), Collider::circle(10.0));
    let ball = app.world.spawn((ball, Body::dynamic(1.0))).id();
    // Like any wall, a plane needs a (fixed) Body to push; without one it only reports.
    let floor = (Transform::at(0.0, 0.0), Collider::plane(Vec2::NEG_Y), Body::fixed());
    app.world.spawn(floor);

    ticks(&mut app, 30);
    assert!((app.world.get::<Transform>(ball).unwrap().pos.y + 10.0).abs() < 1e-3);
}

#[test]
fn a_sensor_reports_but_never_pushes() {
    let mut app = app();
    record(&mut app, &["Hit"]);
    let player = (Name::new("player"), Transform::at(0.0, 0.0), Collider::circle(10.0));
    let player = app.world.spawn((player, Body::dynamic(1.0))).id();
    let coin = (Name::new("coin"), Transform::at(5.0, 0.0), Collider::circle(5.0).as_sensor());
    let coin = app.world.spawn((coin, Body::dynamic(1.0))).id();

    app.tick();
    assert_eq!(app.world.get::<Transform>(player).unwrap().pos, Vec2::ZERO);
    let expected =
        [format!("Hit player#{player} coin#{coin}"), format!("Hit coin#{coin} player#{player}")];
    assert_eq!(app.world.resource::<Seen>().0, expected);
}

#[test]
fn without_a_collider_nothing_collides() {
    let mut app = app();
    record(&mut app, &["Hit"]);
    app.world.spawn((Transform::at(0.0, 0.0), Collider::circle(10.0), Body::dynamic(1.0)));
    app.world.spawn((Transform::at(5.0, 0.0), Body::dynamic(1.0))); // no Collider

    app.tick();
    assert!(app.world.resource::<Seen>().0.is_empty());
}

#[test]
fn parts_of_one_object_and_its_own_rockets_never_collide() {
    let mut app = app();
    record(&mut app, &["Hit"]);
    let ship = (Transform::at(0.0, 0.0), Collider::circle(20.0), Body::dynamic(1.0));
    let ship = app.world.spawn(ship).id();
    app.world.spawn((Transform::at(5.0, 0.0), Collider::circle(5.0), ChildOf(ship))); // its gun
    app.world.spawn((Transform::at(10.0, 0.0), Collider::circle(3.0), Instigator(ship))); // its rocket

    app.tick();
    assert!(app.world.resource::<Seen>().0.is_empty());
}

// ---- gravity, resting contact and Grounded --------------------------------

fn floor_body(app: &mut App) -> Entity {
    let floor = (Name::new("floor"), Transform::at(0.0, 0.0), Collider::plane(Vec2::NEG_Y));
    app.world.spawn((floor, Body::fixed())).id()
}

#[test]
fn gravity_speeds_bodies_up_until_the_fall_limit() {
    let mut app = app();
    app.world.insert_resource(Gravity::down(600.0).with_max_fall(300.0));
    let faller = app.world.spawn((Transform::default(), Velocity::default(), Body::dynamic(1.0)));
    let faller = faller.id();
    let floater =
        (Transform::default(), Velocity::default(), Body::dynamic(1.0).with_gravity_scale(0.0));
    let floater = app.world.spawn(floater).id();
    let no_body = app.world.spawn((Transform::default(), Velocity::new(50.0, 0.0))).id();

    ticks(&mut app, 30); // half a second at 600: 300, right at the limit
    let v = |app: &App, e: Entity| app.world.get::<Velocity>(e).unwrap().v;
    assert!((v(&app, faller).y - 300.0).abs() < 1e-2);
    ticks(&mut app, 30);
    assert_eq!(v(&app, faller).y, 300.0); // capped
    assert_eq!(v(&app, floater), Vec2::ZERO);
    assert_eq!(v(&app, no_body), Vec2::new(50.0, 0.0)); // gravity needs a Body
}

#[test]
fn without_a_gravity_resource_nothing_falls() {
    let mut app = app();
    let e = app.world.spawn((Transform::default(), Velocity::default(), Body::dynamic(1.0))).id();
    ticks(&mut app, 30);
    assert_eq!(app.world.get::<Velocity>(e).unwrap().v, Vec2::ZERO);
}

#[test]
fn a_falling_ball_lands_stays_grounded_and_hits_once() {
    let mut app = app();
    app.world.insert_resource(Gravity::down(1200.0));
    record(&mut app, &["Hit", "HitEnd"]);
    let ball = (Name::new("ball"), Transform::at(0.0, -50.0), Velocity::default());
    let ball =
        app.world.spawn((ball, Collider::circle(10.0), Body::dynamic(1.0), Grounded::default()));
    let ball = ball.id();
    let floor = floor_body(&mut app);

    ticks(&mut app, 30); // falls 40 and lands
    // Resting: grounded on every tick, never sinking, never bouncing.
    for _ in 0..60 {
        app.tick();
        let g = app.world.get::<Grounded>(ball).unwrap();
        assert!(g.on_ground && g.ground == Some(floor));
        assert_eq!(g.normal, Vec2::NEG_Y); // up, out of the floor
        assert!((app.world.get::<Transform>(ball).unwrap().pos.y + 10.0).abs() < 1e-3);
    }
    let (b, f) = (format!("ball#{ball}"), format!("floor#{floor}"));
    let once = [format!("Hit {b} {f}"), format!("Hit {f} {b}")];
    assert_eq!(app.world.resource::<Seen>().0, once); // no HitEnd while resting
}

#[test]
fn jumping_leaves_the_ground() {
    let mut app = app();
    app.world.insert_resource(Gravity::down(1200.0));
    record(&mut app, &["HitEnd"]);
    let ball = (Transform::at(0.0, -10.0), Velocity::default(), Collider::circle(10.0));
    let ball = app.world.spawn((ball, Body::dynamic(1.0), Grounded::default())).id();
    floor_body(&mut app);
    ticks(&mut app, 5);
    assert!(app.world.get::<Grounded>(ball).unwrap().on_ground);

    app.world.get_mut::<Velocity>(ball).unwrap().v.y = -400.0; // jump
    app.tick();
    assert_eq!(*app.world.get::<Grounded>(ball).unwrap(), Grounded::default());
    assert_eq!(app.world.resource::<Seen>().0.len(), 2); // HitEnd on both sides
}

#[test]
fn a_wall_or_a_sensor_is_not_ground() {
    let mut app = app();
    app.world.insert_resource(Gravity::down(1200.0));
    // Pressed against a wall on its right, in the air.
    let ball = (Transform::at(-200.0, -100.0), Velocity::new(300.0, 0.0), Collider::circle(10.0));
    let ball = app.world.spawn((ball, Body::dynamic(1.0), Grounded::default())).id();
    app.world.spawn((Transform::at(-180.0, 0.0), Collider::rect(20.0, 600.0), Body::fixed()));
    // Standing inside a sensor (a ladder, say) at the same time.
    let ladder = (Transform::at(-200.0, -100.0), Collider::rect(30.0, 200.0).as_sensor());
    app.world.spawn((ladder, Body::fixed()));

    for _ in 0..10 {
        app.tick();
        assert!(!app.world.get::<Grounded>(ball).unwrap().on_ground);
    }
}

// ---- rays -----------------------------------------------------------------------

#[test]
fn a_ray_enters_through_the_side_it_comes_from() {
    use tinr_engine::physics::collision::ray::ray;
    let at = |x: f32, y: f32| GlobalTransform { pos: Vec2::new(x, y), rot: 0.0, scale: 1.0 };
    let enter = |c: &Collider, g: GlobalTransform, from: (f32, f32), to: (f32, f32)| {
        ray(&c.shape.place(&g), from.into(), to.into()).map(|h| (h.point, h.normal))
    };
    // A thin, high wall at x = 50 to 60.
    let wall = Collider::rect(10.0, 400.0);
    let hit = enter(&wall, at(55.0, 0.0), (0.0, 0.0), (100.0, 0.0));
    assert_eq!(hit, Some((Vec2::new(50.0, 0.0), Vec2::NEG_X)));
    let hit = enter(&wall, at(55.0, 0.0), (100.0, 0.0), (0.0, 0.0));
    assert_eq!(hit, Some((Vec2::new(60.0, 0.0), Vec2::X)));
    assert_eq!(enter(&wall, at(55.0, 0.0), (0.0, 0.0), (49.0, 0.0)), None, "too short");
    assert_eq!(enter(&wall, at(55.0, 0.0), (0.0, 300.0), (100.0, 300.0)), None, "past its end");
    assert_eq!(enter(&wall, at(55.0, 0.0), (55.0, 0.0), (100.0, 0.0)), None, "starts inside");

    let ball = Collider::circle(10.0);
    let hit = enter(&ball, at(50.0, 0.0), (0.0, 0.0), (100.0, 0.0));
    assert_eq!(hit, Some((Vec2::new(40.0, 0.0), Vec2::NEG_X)));
    assert_eq!(enter(&ball, at(50.0, 20.0), (0.0, 0.0), (100.0, 0.0)), None);

    let floor = Collider::plane(Vec2::NEG_Y);
    let hit = enter(&floor, at(0.0, 50.0), (30.0, 0.0), (30.0, 100.0));
    assert_eq!(hit, Some((Vec2::new(30.0, 50.0), Vec2::NEG_Y)));
    assert_eq!(enter(&floor, at(0.0, 50.0), (30.0, 100.0), (30.0, 0.0)), None, "from below");
}

#[test]
fn a_point_is_inside_a_shape_or_not() {
    use tinr_engine::physics::collision::ray::inside;
    let p = Vec2::new;
    assert!(inside(&circle(10.0, 0.0, 5.0), p(14.0, 0.0)));
    assert!(!inside(&circle(10.0, 0.0, 5.0), p(14.0, 4.0)));
    assert!(inside(&floor(), p(300.0, 1.0)) && !inside(&floor(), p(300.0, -1.0)));
    // In a box 20 x 4; and in the same box, but only once it is turned upright.
    assert!(inside(&rect(0.0, 0.0, 20.0, 4.0, 0.0), p(9.0, 1.0)));
    assert!(!inside(&rect(0.0, 0.0, 20.0, 4.0, 0.0), p(1.0, 9.0)));
    assert!(inside(&rect(0.0, 0.0, 20.0, 4.0, 2.0 * FRAC_PI_4), p(1.0, 9.0)));
}
