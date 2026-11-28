//! Part 2: names and the log, relationships, the hierarchy and the event bus.

use tinr_engine::prelude::*;
use tinr_engine::runtime::log::Level;
use tinr_engine::scene::relations::RelationsPlugin;
use tinr_engine::scene::transform::TransformPlugin;

#[test]
fn the_log_stamps_each_line_with_the_tick() {
    let mut app = App::new(60);
    app.add_systems(phase::Gameplay, |time: Res<Time>, mut log: ResMut<Log>| {
        if time.tick == 2 {
            log.error("something broke");
        }
    });
    for _ in 0..3 {
        app.tick();
    }
    let log = app.world.resource::<Log>();
    assert_eq!(log.errors, 1);
    assert_eq!(log.text(Some(Level::Error)), "[2] error: something broke");
}

#[test]
fn a_label_shows_the_name_and_the_id() {
    let mut world = World::new();
    let sun = world.spawn(Name::new("sun")).id();
    let rock = world.spawn_empty().id();
    assert_eq!(label(&world, sun), format!("sun#{sun}"));
    assert_eq!(label(&world, rock), format!("#{rock}"));
}

#[test]
fn despawning_an_owner_despawns_what_it_owns() {
    let mut world = World::new();
    let boss = world.spawn(Name::new("boss")).id();
    let minions: Vec<Entity> = (0..3).map(|_| world.spawn(OwnedBy(boss)).id()).collect();
    assert_eq!(world.get::<Owns>(boss).unwrap().len(), 3); // bevy filled the reverse list

    world.despawn(boss);
    assert!(minions.iter().all(|&m| world.get_entity(m).is_err()));
}

#[test]
fn despawning_an_instigator_only_removes_the_relationship() {
    let mut world = World::new();
    let player = world.spawn(Name::new("player")).id();
    let rocket = world.spawn(Instigator(player)).id();

    world.despawn(player);
    assert!(world.get_entity(rocket).is_ok());
    assert!(world.get::<Instigator>(rocket).is_none());
}

#[test]
fn child_of_despawns_the_whole_subtree() {
    let mut world = World::new();
    let sun = world.spawn_empty().id();
    let planet = world.spawn(ChildOf(sun)).id();
    let moon = world.spawn(ChildOf(planet)).id();
    assert_eq!(world.get::<Children>(sun).unwrap().len(), 1);

    world.despawn(sun);
    assert!(world.get_entity(planet).is_err());
    assert!(world.get_entity(moon).is_err());
}

#[test]
fn a_relationship_that_would_loop_is_removed_and_logged() {
    let mut app = App::new(60);
    app.add_plugin(RelationsPlugin);
    let world = &mut app.world;
    let a = world.spawn(Name::new("a")).id();
    let b = world.spawn((Name::new("b"), ChildOf(a))).id();
    let c = world.spawn((Name::new("c"), ChildOf(b))).id();

    // a's parent would be c: a -> c -> b -> a. The observer runs inside insert(),
    // and its command is applied before insert() returns.
    world.entity_mut(a).insert(ChildOf(c));
    assert!(world.get::<ChildOf>(a).is_none());
    assert_eq!(
        world.resource::<Log>().text(Some(Level::Error)),
        format!("[0] error: ChildOf: cycle a#{a} -> c#{c} -> b#{b} -> a#{a}; relationship removed")
    );
}

#[test]
fn spin_turns_and_scale_starts_at_one() {
    let mut app = App::new(60);
    app.add_plugin(TransformPlugin);
    let e = app.world.spawn((Transform::at(0.0, 0.0), Spin { speed: 6.0 })).id();
    for _ in 0..30 {
        app.tick();
    }
    let t = app.world.get::<Transform>(e).unwrap();
    assert!((t.rot - 3.0).abs() < 1e-4); // 6 radians per second, for half a second
    assert_eq!(t.scale, 1.0);
}

#[test]
fn a_child_is_placed_inside_its_parent() {
    use std::f32::consts::FRAC_PI_2;

    let mut app = App::new(60);
    app.add_plugin(TransformPlugin);
    // The parent is at (100, 0), turned a quarter turn, twice as big.
    let parent =
        app.world.spawn(Transform::at(100.0, 0.0).with_rot(FRAC_PI_2).with_scale(2.0)).id();
    let child = app.world.spawn((Transform::at(10.0, 0.0), ChildOf(parent))).id();

    app.tick();
    let g = app.world.get::<GlobalTransform>(child).unwrap();
    // (10, 0) turned a quarter turn is (0, 10); twice as far away is (0, 20).
    assert!(g.pos.distance(Vec2::new(100.0, 20.0)) < 1e-4);
    assert_eq!((g.rot, g.scale), (FRAC_PI_2, 2.0));
}

#[test]
fn a_moon_orbits_because_its_planet_spins() {
    use std::f32::consts::PI;

    let mut app = App::new(60);
    app.add_plugin(TransformPlugin);
    let planet = app.world.spawn((Transform::at(0.0, 0.0), Spin { speed: PI })).id();
    let moon = app.world.spawn((Transform::at(50.0, 0.0), ChildOf(planet))).id();

    for _ in 0..60 {
        app.tick();
    }
    // One second at half a turn per second: the moon is on the other side.
    let g = app.world.get::<GlobalTransform>(moon).unwrap();
    assert!(g.pos.distance(Vec2::new(-50.0, 0.0)) < 1e-3);
    // Its own Transform never changed.
    assert_eq!(app.world.get::<Transform>(moon).unwrap().pos, Vec2::new(50.0, 0.0));
}

#[test]
fn a_frame_without_a_tick_still_places_new_entities() {
    let mut app = App::new(60);
    app.add_plugin(TransformPlugin);
    let e = app.world.spawn(Transform::at(5.0, 5.0)).id();

    assert_eq!(app.frame(0.001), 0); // too short for a tick
    assert_eq!(app.world.get::<GlobalTransform>(e).unwrap().pos, Vec2::new(5.0, 5.0));
}

#[test]
fn a_handler_fires_an_event_caused_by_the_one_it_handles() {
    let mut app = App::new(60);
    let moon = app.world.spawn(Name::new("moon")).id();
    app.world.resource_mut::<EventBus>().observe("Damaged", |world, ev| {
        if ev.get("amount").as_num().unwrap_or(0.0) >= 10.0 {
            let died = GameEvent::new("Died").on(ev.target.unwrap()).caused_by(ev);
            fire(world, died);
        }
    });

    fire(&mut app.world, GameEvent::new("Damaged").on(moon).with("amount", 12));
    let bus = app.world.resource::<EventBus>();
    let died = bus.history.back().unwrap();
    assert_eq!((died.name.as_str(), died.cause, died.depth), ("Died", Some(1), 1));
    assert_eq!(
        bus.format_chain(&app.world, died.id),
        format!("#1 Damaged -> moon#{moon} (amount=12)\n#2   Died -> moon#{moon}")
    );
}

#[test]
fn an_endless_chain_is_cut_and_logged() {
    let mut app = App::new(60);
    app.world.resource_mut::<EventBus>().observe("Ping", |world, ev| {
        fire(world, GameEvent::new("Ping").caused_by(ev)); // fires itself, forever
    });

    fire(&mut app.world, GameEvent::new("Ping"));
    assert_eq!(app.world.resource::<EventBus>().history.len(), 17); // depths 0 to 16
    let log = app.world.resource::<Log>();
    assert_eq!(log.errors, 1);
    assert!(log.text(None).contains("event chain deeper than 16, dropped 'Ping'"));
}

#[test]
fn a_system_fires_events_through_commands() {
    let mut app = App::new(60);
    app.add_systems(phase::Gameplay, |time: Res<Time>, mut commands: Commands| {
        if time.tick == 1 {
            commands.fire(GameEvent::new("Started"));
        }
    });

    app.tick();
    let names: Vec<_> =
        app.world.resource::<EventBus>().history.iter().map(|e| e.name.clone()).collect();
    assert_eq!(names, ["Started"]);
}

/// A sun, a planet ChildOf the sun, and a moon ChildOf the planet.
fn solar_system(world: &mut World) -> (Entity, Entity, Entity) {
    let sun = world.spawn(Name::new("sun")).id();
    let planet = world.spawn((Name::new("planet"), ChildOf(sun))).id();
    let moon = world.spawn((Name::new("moon"), ChildOf(planet))).id();
    (sun, planet, moon)
}

#[derive(Resource, Default)]
struct Visited(Vec<Entity>);

#[test]
fn an_event_bubbles_from_the_moon_up_to_the_sun() {
    let mut app = App::new(60);
    let (sun, planet, moon) = solar_system(&mut app.world);
    app.world.init_resource::<Visited>();
    let mut bus = app.world.resource_mut::<EventBus>();
    bus.bubble::<ChildOf>("Damaged");
    bus.observe("Damaged", |world, ev| {
        world.resource_mut::<Visited>().0.push(ev.current.unwrap());
    });

    fire(&mut app.world, GameEvent::new("Damaged").on(moon));
    assert_eq!(app.world.resource::<Visited>().0, [moon, planet, sun]);
}

#[test]
fn a_handler_can_stop_the_bubbling() {
    let mut app = App::new(60);
    let (_sun, planet, moon) = solar_system(&mut app.world);
    app.world.init_resource::<Visited>();
    let mut bus = app.world.resource_mut::<EventBus>();
    bus.bubble::<ChildOf>("Damaged");
    bus.observe("Damaged", move |world, ev| {
        world.resource_mut::<Visited>().0.push(ev.current.unwrap());
        if ev.current == Some(planet) {
            ev.stopped = true; // the planet's shield takes it: the sun never hears of it
        }
    });

    fire(&mut app.world, GameEvent::new("Damaged").on(moon));
    assert_eq!(app.world.resource::<Visited>().0, [moon, planet]);
}
