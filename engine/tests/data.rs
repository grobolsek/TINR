//! Part 3: data files, the registry, prefabs, levels, physics and input.

use tinr_engine::assets::reload::reload_changed;
use tinr_engine::data::de::from_data;
use tinr_engine::data::registry::Registry;
use tinr_engine::data::tree::parse_yaml;
use tinr_engine::input::actions::InputBindings;
use tinr_engine::physics::collision::collider::ColliderShape;
use tinr_engine::prelude::*;
use tinr_engine::scene::level::check_all;

const PLAYER: &str = "\
name: Player
components:
  Transform: {}
  Sprite: {shape: circle, radius: 12, color: [70, 150, 255]}
";

#[test]
fn every_value_knows_its_file_and_line() {
    let data = parse_yaml(PLAYER, "prefabs/player.yaml").unwrap();
    assert_eq!(data.get("name").unwrap().as_str(), Some("Player"));
    let sprite = data.get("components").unwrap().get("Sprite").unwrap();
    assert_eq!(sprite.loc.to_string(), "prefabs/player.yaml:4");
    assert_eq!(sprite.get("radius").unwrap().as_f64(), Some(12.0)); // an integer is a number too
    assert_eq!(sprite.get("color").unwrap().as_list().unwrap().len(), 3);
}

#[test]
fn mistakes_are_reported_with_file_and_line() {
    let err = parse_yaml("name: a\nname: b\n", "twice.yaml").unwrap_err();
    assert_eq!(err.to_string(), "twice.yaml:2: YAML syntax: duplicated key in mapping");

    let list = parse_yaml("- 1\n- 2\n", "list.yaml").unwrap();
    let err = list.map("prefab").unwrap_err();
    assert_eq!(err.to_string(), "list.yaml:1: prefab: expected a mapping, got a list");
}

#[test]
fn components_are_read_from_data_with_serde() {
    let text = "{shape: circle, radius: 12, color: [70, 150, 255]}";
    let sprite: Sprite = from_data(&parse_yaml(text, "sprite.yaml").unwrap()).unwrap();
    let expected =
        Sprite { shape: Shape::Circle, radius: 12.0, color: [70, 150, 255], ..Default::default() };
    assert_eq!(sprite, expected);

    // Fields that are not given keep their default: scale stays 1.
    let t: Transform = from_data(&parse_yaml("pos: [10, -5]", "t.yaml").unwrap()).unwrap();
    assert_eq!((t.pos, t.rot, t.scale), (Vec2::new(10.0, -5.0), 0.0, 1.0));
}

#[test]
fn a_wrong_value_is_reported_at_its_line() {
    let read = |text: &str| from_data::<Sprite>(&parse_yaml(text, "s.yaml").unwrap()).unwrap_err();
    assert_eq!(
        read("shape: circle\ncolour: [255, 0, 0]\n").to_string(),
        "s.yaml:2: unknown field `colour`, expected one of `shape`, `size`, `radius`, `color`, `layer`, `atlas`, `region`, `flip_x`, `slice`, `offset`, `angle`"
    );
    assert_eq!(
        read("radius: big").to_string(),
        "s.yaml:1: invalid type: string \"big\", expected f32"
    );
    assert_eq!(
        read("color: [255, 0, 300]").to_string(),
        "s.yaml:1: invalid value: integer `300`, expected u8"
    );
    assert_eq!(
        read("shape: triangle").to_string(),
        "s.yaml:1: unknown variant `triangle`, expected `rect` or `circle`"
    );

    let err = from_data::<Lifetime>(&parse_yaml("{}", "rocket.yaml").unwrap()).unwrap_err();
    assert_eq!(err.to_string(), "rocket.yaml:1: missing field `remaining`");
}

#[test]
fn the_registry_builds_components_by_name() {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins);
    let text = "Sprite: {shape: circle, radius: 4}\nVelocity: {v: [30, 0]}\n";
    let data = parse_yaml(text, "spark.yaml").unwrap();
    let registry = app.world.resource::<Registry>();
    let templates: Vec<_> =
        data.map("spark").unwrap().iter().map(|(key, value)| registry.build(key, value)).collect();

    let mut entity = app.world.spawn_empty();
    for template in templates {
        template.unwrap().insert_into(&mut entity);
    }
    let e = entity.id();
    assert_eq!(app.world.get::<Sprite>(e).unwrap().radius, 4.0);
    assert_eq!(app.world.get::<Velocity>(e).unwrap().v, Vec2::new(30.0, 0.0));
}

#[test]
fn an_unknown_component_lists_the_known_ones() {
    let mut registry = Registry::default();
    registry.component::<Sprite>("Sprite").component::<Transform>("Transform");
    let data = parse_yaml("Transfrom: {}\n", "spark.yaml").unwrap();
    let (key, value) = &data.map("spark").unwrap()[0];
    let err = registry.build(key, value).err().unwrap();
    assert_eq!(
        err.to_string(),
        "spark.yaml:1: unknown component 'Transfrom' (known: Sprite, Transform)"
    );
}

/// A fresh folder for files a test writes; `name` keeps parallel tests apart.
fn temp_folder(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("tinr-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn assets_are_found_by_path_and_parsed_once() {
    let root = temp_folder("assets");
    std::fs::create_dir_all(root.join("prefabs/enemies")).unwrap();
    std::fs::write(root.join("prefabs/enemies/grunt.yaml"), "name: Grunt\n").unwrap();
    std::fs::write(root.join("prefabs/player.yaml"), "name: Player\n").unwrap();

    let mut assets = Assets::new(&root);
    assets.add("prefabs/wall", "name: Wall\n"); // in memory only
    assert_eq!(assets.keys("prefabs"), ["enemies/grunt", "player", "wall"]);

    let grunt = assets.load("prefabs/enemies/grunt").unwrap();
    assert_eq!(grunt.get("name").unwrap().as_str(), Some("Grunt"));
    assert_eq!(grunt.loc.to_string(), "prefabs/enemies/grunt.yaml:1");
    // The second load returns the same parsed tree.
    assert!(std::sync::Arc::ptr_eq(&grunt, &assets.load("prefabs/enemies/grunt").unwrap()));
    assert_eq!(assets.load("prefabs/wall").unwrap().get("name").unwrap().as_str(), Some("Wall"));

    let err = assets.load("prefabs/enemies/grnt").unwrap_err();
    assert_eq!(err.to_string(), "file not found: prefabs/enemies/grnt.yaml");
}

const GRUNT: &str = "\
name: Grunt
components:
  Transform: {}
  Velocity: {}
  Sprite: {shape: rect, size: [22, 22], color: [220, 70, 70]}
";

const BOSS: &str = "\
extends: enemies/grunt
name: Boss
components:
  Sprite: {size: [44, 44]}
remove: [Velocity]
";

/// An App with the engine's plugins and these files in memory.
fn app_with(files: &[(&str, &str)]) -> App {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins);
    let mut assets = app.world.resource_mut::<Assets>();
    for (path, text) in files {
        assets.add(path, text);
    }
    app
}

#[test]
fn a_prefab_extends_another_field_by_field() {
    let mut app = app_with(&[("prefabs/enemies/grunt", GRUNT), ("prefabs/enemies/boss", BOSS)]);
    let boss = spawn_prefab(&mut app.world, "enemies/boss", Some(Vec2::new(0.0, -300.0))).unwrap();

    let sprite = app.world.get::<Sprite>(boss).unwrap();
    assert_eq!(sprite.size, Vec2::new(44.0, 44.0)); // the boss's own
    assert_eq!(sprite.color, [220, 70, 70]); // inherited, field by field
    assert!(app.world.get::<Velocity>(boss).is_none()); // removed
    assert_eq!(app.world.get::<Name>(boss).unwrap().as_str(), "Boss");
    assert_eq!(app.world.get::<Transform>(boss).unwrap().pos, Vec2::new(0.0, -300.0));
}

#[test]
fn prefab_mistakes_are_found_when_it_is_compiled() {
    let mut app = app_with(&[
        ("prefabs/a", "extends: b\n"),
        ("prefabs/b", "extends: a\n"),
        ("prefabs/typo", "name: Typo\ncomponents:\n  Sprite: {radius: big}\n"),
        ("prefabs/key", "name: Key\ncomponets: {}\n"),
    ]);
    let mut error = |key: &str| spawn_prefab(&mut app.world, key, None).unwrap_err().to_string();
    assert_eq!(error("a"), "prefabs/b.yaml:1: prefabs go in a circle: a -> b -> a");
    assert_eq!(
        error("typo"),
        "prefabs/typo.yaml:3: Sprite: invalid type: string \"big\", expected f32"
    );
    // The message goes on to list the allowed keys.
    assert!(error("key").starts_with("prefabs/key.yaml:2: unknown key 'componets' (allowed:"));
    assert_eq!(error("nope"), "file not found: prefabs/nope.yaml");
}

const SHIP: &str = "\
name: Ship
components:
  Transform: {}
children:
  - prefab: turret
    components: {Transform: {pos: [10, 0]}}
  - {prefab: turret, components: {Transform: {pos: [-10, 0]}}}
  - {prefab: drone, relations: [OwnedBy]}
";

const TURRET: &str = "\
name: Turret
components:
  Transform: {}
  Sprite: {size: [6, 6]}
";

#[test]
fn children_are_spawned_with_their_parent_and_related_to_it() {
    let mut app = app_with(&[
        ("prefabs/ship", SHIP),
        ("prefabs/turret", TURRET),
        ("prefabs/drone", "name: Drone\ncomponents:\n  Transform: {pos: [0, 50]}\n"),
    ]);
    let ship = spawn_prefab(&mut app.world, "ship", Some(Vec2::new(100.0, 0.0))).unwrap();

    let turrets: Vec<Entity> = app.world.get::<Children>(ship).unwrap().iter().collect();
    let x = |e: Entity| app.world.get::<Transform>(e).unwrap().pos.x;
    assert_eq!(turrets.iter().map(|&t| x(t)).collect::<Vec<_>>(), [10.0, -10.0]);
    let drone = app.world.get::<Owns>(ship).unwrap().iter().next().unwrap();
    assert!(app.world.get::<ChildOf>(drone).is_none()); // owned, but not placed inside the ship

    app.world.despawn(ship); // ChildOf and OwnedBy both delete
    assert!(app.world.get_entity(drone).is_err());
}

#[test]
fn an_unknown_relation_is_reported_where_it_is_named() {
    let ship = "name: Ship\nchildren:\n  - {prefab: turret, relations: [ChildOff]}\n";
    let mut app = app_with(&[("prefabs/ship", ship), ("prefabs/turret", TURRET)]);
    let err = spawn_prefab(&mut app.world, "ship", None).unwrap_err();
    assert_eq!(
        err.to_string(),
        "prefabs/ship.yaml:3: unknown relation 'ChildOff' (known: ChildOf, Instigator, OwnedBy)"
    );
}

#[test]
fn a_level_spawns_its_prefabs_with_their_changes() {
    let level = "\
spawns:
  - {prefab: enemies/grunt, at: [250, -120]}
  - {prefab: enemies/boss, at: [0, -190], components: {Sprite: {color: [0, 0, 255]}}}
";
    let mut app = app_with(&[
        ("prefabs/enemies/grunt", GRUNT),
        ("prefabs/enemies/boss", BOSS),
        ("levels/test", level),
    ]);
    let spawned = load_level(&mut app.world, "test").unwrap();
    assert_eq!(spawned.len(), 2);
    let boss = app.world.get::<Sprite>(spawned[1]).unwrap();
    // The level changes one field; the rest still comes from the prefab.
    assert_eq!((boss.size, boss.color), (Vec2::new(44.0, 44.0), [0, 0, 255]));
}

#[test]
fn check_all_finds_every_mistake_and_a_bad_level_spawns_nothing() {
    let level = "spawns:\n  - {prefab: enemies/grunt}\n  - {prefab: enemies/grnt}\n";
    let mut app = app_with(&[
        ("prefabs/enemies/grunt", GRUNT),
        ("prefabs/typo", "name: Typo\ncomponents:\n  Sprite: {colour: [1, 2, 3]}\n"),
        ("levels/broken", level),
    ]);
    let (checked, errors) = check_all(&mut app.world);
    assert_eq!(checked, 3);
    let errors: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
    assert_eq!(errors.len(), 2);
    assert!(errors[0].starts_with("prefabs/typo.yaml:3: Sprite: unknown field `colour`"));
    assert_eq!(errors[1], "levels/broken.yaml:3: file not found: prefabs/enemies/grnt.yaml");

    assert!(load_level(&mut app.world, "broken").is_err());
    assert_eq!(app.world.query::<&Name>().iter(&app.world).count(), 0); // not even the grunt
}

/// Writes a file and moves its modification time forward, as an editor would.
fn edit_file(path: &std::path::Path, text: &str, seconds_later: u64) {
    std::fs::write(path, text).unwrap();
    let file = std::fs::File::options().write(true).open(path).unwrap();
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(seconds_later);
    file.set_modified(later).unwrap();
}

#[test]
fn a_changed_file_is_reloaded_and_a_broken_one_keeps_the_old_data() {
    let root = temp_folder("reload");
    std::fs::create_dir_all(root.join("prefabs")).unwrap();
    let file = root.join("prefabs/box.yaml");
    std::fs::write(&file, "components:\n  Sprite: {color: [1, 1, 1]}\n").unwrap();

    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins);
    app.world.insert_resource(Assets::new(&root));
    let color = |app: &mut App| {
        let e = spawn_prefab(&mut app.world, "box", None).unwrap();
        app.world.get::<Sprite>(e).unwrap().color
    };
    assert_eq!(color(&mut app), [1, 1, 1]);
    assert_eq!(reload_changed(&mut app.world), None); // nothing changed yet

    edit_file(&file, "components:\n  Sprite: {color: [2, 2, 2]}\n", 10);
    assert_eq!(reload_changed(&mut app.world), Some(vec!["prefabs/box.yaml".to_string()]));
    assert_eq!(color(&mut app), [2, 2, 2]);

    edit_file(&file, "components:\n  Sprite: {colour: [3, 3, 3]}\n", 20);
    reload_changed(&mut app.world);
    assert_eq!(color(&mut app), [2, 2, 2]); // the mistake did not get in
    let log = app.world.resource::<Log>().text(None);
    assert!(log.contains("prefabs/box.yaml:2: Sprite: unknown field `colour`"));
    assert_eq!(reload_changed(&mut app.world), None); // and it is reported once
}

#[test]
fn a_prefab_that_contains_itself_is_reported() {
    let mut app = app_with(&[("prefabs/doll", "name: Doll\nchildren:\n  - {prefab: doll}\n")]);
    let err = spawn_prefab(&mut app.world, "doll", None).unwrap_err();
    assert_eq!(err.to_string(), "prefabs/doll.yaml:3: prefabs go in a circle: doll -> doll");
}

#[test]
fn colliders_and_bodies_are_read_from_data() {
    let read = |text: &str| from_data::<Collider>(&parse_yaml(text, "c.yaml").unwrap());
    assert_eq!(
        read("{shape: rect, size: [24, 40], layer: Player, mask: [World]}").unwrap(),
        Collider::rect(24.0, 40.0).with_layer("Player").with_mask(&["World"])
    );
    assert_eq!(
        read("{shape: circle, radius: 5, sensor: true}").unwrap(),
        Collider::circle(5.0).as_sensor()
    );
    assert_eq!(
        read("{shape: plane, normal: [0, -2]}").unwrap().shape,
        ColliderShape::Plane { normal: Vec2::NEG_Y } // made unit length
    );
    let error = |text: &str| read(text).unwrap_err().to_string();
    assert_eq!(error("shape: rect"), "c.yaml:1: a rect needs 'size'");
    assert_eq!(error("{shape: circle, radius: 0}"), "c.yaml:1: radius must be above 0, got 0");
    assert_eq!(error("{shape: plane, normal: [0, 0]}"), "c.yaml:1: normal must not be [0, 0]");
    assert_eq!(error("radius: 5"), "c.yaml:1: missing field `shape`");

    let body: Body = from_data(&parse_yaml("{static: true}", "b.yaml").unwrap()).unwrap();
    assert!(body.is_static && body.inverse_mass() == 0.0);
    let body: Body = from_data(&parse_yaml("{mass: 3}", "b.yaml").unwrap()).unwrap();
    assert_eq!(body, Body::dynamic(3.0));
}

#[test]
fn a_prefab_can_change_one_field_of_an_inherited_collider() {
    let wall = "components:\n  Collider: {shape: rect, size: [40, 40], layer: World}\n";
    let long = "extends: wall\ncomponents:\n  Collider: {size: [200, 40]}\n";
    let mut app = app_with(&[("prefabs/wall", wall), ("prefabs/long", long)]);
    let e = spawn_prefab(&mut app.world, "long", None).unwrap();
    assert_eq!(
        app.world.get::<Collider>(e).unwrap(),
        &Collider::rect(200.0, 40.0).with_layer("World")
    );
    assert!(app.world.get::<Transform>(e).is_some()); // a Collider requires one
}

#[test]
fn bindings_are_checked_with_the_rest() {
    let mut app = app_with(&[("settings/inputs/input", "bindings:\n  jump: space\n")]);
    let (checked, errors) = check_all(&mut app.world);
    assert_eq!(checked, 1);
    assert_eq!(
        errors[0].to_string(),
        "settings/inputs/input.yaml:2: jump: expected a list, got text"
    );
}

/// The keys of an action, after the bindings were loaded.
fn keys_of(app: &mut App, action: &str) -> Vec<String> {
    app.frame(1.0 / 60.0);
    app.world.resource::<InputBindings>().actions.get(action).cloned().unwrap_or_default()
}

#[test]
fn an_input_file_adds_the_keys_of_those_it_extends() {
    let main = "extends: [dev]\nbindings:\n  jump: [space]\n  run: [d]\n";
    let dev = "extends: more.yaml\nbindings:\n  jump: [j, space]\n  fly: [f]\n";
    let more = "bindings:\n  slow: [m]\n";
    let files = [
        ("settings/inputs/input", main),
        ("settings/inputs/dev", dev),
        ("settings/inputs/more", more),
    ];
    let mut app = app_with(&files);
    assert_eq!(keys_of(&mut app, "run"), ["d"]);
    assert_eq!(keys_of(&mut app, "fly"), ["f"], "only in dev");
    assert_eq!(keys_of(&mut app, "slow"), ["m"], "dev extends that one");
    assert_eq!(keys_of(&mut app, "jump"), ["j", "space"], "in both: all of them, once");
}

#[test]
fn an_input_file_nobody_extends_does_nothing_but_is_checked() {
    let main = "bindings:\n  jump: [space]\n";
    let mut app = app_with(&[
        ("settings/inputs/input", main),
        ("settings/inputs/dev", "bindings:\n  fly: f\n"),
    ]);
    assert!(keys_of(&mut app, "fly").is_empty());
    let (checked, errors) = check_all(&mut app.world);
    assert_eq!(checked, 2);
    assert_eq!(errors[0].to_string(), "settings/inputs/dev.yaml:2: fly: expected a list, got text");
}

#[test]
fn a_wrong_extends_in_an_input_file_is_reported_at_its_line() {
    let mut app =
        app_with(&[("settings/inputs/input", "bindings:\n  jump: [w]\nextends: [nothing]\n")]);
    let errors = check_all(&mut app.world).1;
    let expected = "settings/inputs/input.yaml:3: file not found: settings/inputs/nothing.yaml";
    assert_eq!(errors[0].to_string(), expected);

    let mut app = app_with(&[
        ("settings/inputs/input", "extends: dev\n"),
        ("settings/inputs/dev", "extends: input\n"),
    ]);
    let errors = check_all(&mut app.world).1;
    let circles = errors.iter().filter(|e| e.to_string().contains("in a circle")).count();
    assert_eq!(circles, 2, "one for each file: {errors:?}");
}

#[derive(Resource, serde::Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
struct Rules {
    lives: u32,
}

#[test]
fn settings_are_checked_with_the_rest() {
    let mut app = app_with(&[("rules", "lives: 3\nlifes: 4\n")]);
    app.register_settings::<Rules>("rules");
    let (checked, errors) = check_all(&mut app.world);
    assert_eq!((checked, errors.len()), (1, 1));
    assert!(errors[0].to_string().starts_with("rules.yaml:2: unknown field `lifes`"));
}

#[test]
fn settings_are_there_at_the_start_and_change_with_the_file() {
    let root = temp_folder("settings");
    let file = root.join("rules.yaml");
    std::fs::write(&file, "lives: 3\n").unwrap();
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins);
    app.world.insert_resource(Assets::new(&root));
    app.register_settings::<Rules>("rules");
    app.startup();
    assert_eq!(app.world.resource::<Rules>(), &Rules { lives: 3 });

    edit_file(&file, "lives: 5\n", 10);
    reload_changed(&mut app.world);
    assert_eq!(app.world.resource::<Rules>(), &Rules { lives: 5 });
    edit_file(&file, "lives: many\n", 20);
    reload_changed(&mut app.world);
    assert_eq!(app.world.resource::<Rules>(), &Rules { lives: 5 }, "a mistake: the old ones stay");
}

#[derive(Resource, serde::Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
struct Taste {
    volume: u32,
    size: [u32; 2],
}

/// The mistakes in these two files.
fn mistakes_in(all: &str, user: &str) -> Vec<String> {
    let mut app = app_with(&[("all", all), ("user", user)]);
    app.register_user_settings::<Taste>("all", "user");
    check_all(&mut app.world).1.iter().map(|e| e.to_string()).collect()
}

#[test]
fn a_user_file_changes_only_what_is_in_it() {
    let root = temp_folder("user");
    std::fs::write(root.join("all.yaml"), "volume: 3\nsize: [800, 600]\n").unwrap();
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins);
    app.world.insert_resource(Assets::new(&root));
    app.register_user_settings::<Taste>("all", "user");
    app.startup();
    let taste = |app: &App| {
        let Taste { volume, size } = app.world.resource::<Taste>();
        (*volume, *size)
    };
    assert_eq!(taste(&app), (3, [800, 600]), "it does not have to be there");

    // Made while the game runs, then only comments in it, then deleted.
    let file = root.join("user.yaml");
    std::fs::write(&file, "volume: 7\n").unwrap();
    reload_changed(&mut app.world);
    assert_eq!(taste(&app), (7, [800, 600]));
    edit_file(&file, "# volume: 7\n", 10);
    reload_changed(&mut app.world);
    assert_eq!(taste(&app), (3, [800, 600]));
    edit_file(&file, "size: [100, 50]\n", 20);
    reload_changed(&mut app.world);
    assert_eq!(taste(&app), (3, [100, 50]));
    std::fs::remove_file(&file).unwrap();
    reload_changed(&mut app.world);
    assert_eq!(taste(&app), (3, [800, 600]));
}

#[test]
fn mistakes_in_a_user_file_are_reported_there() {
    let all = "volume: 3\nsize: [800, 600]\n";
    assert!(mistakes_in(all, "volume: 5\n").is_empty());
    let unknown = mistakes_in(all, "volume: 5\nvolum: 5\n");
    assert!(unknown[0].starts_with("user.yaml:2: unknown field `volum`"), "{unknown:?}");
    let wrong = mistakes_in(all, "volume: loud\n");
    assert!(wrong[0].starts_with("user.yaml:1: invalid type"), "{wrong:?}");
    // The other one has to be complete, whatever the user file has.
    let missing = mistakes_in("size: [800, 600]\n", "volume: 5\n");
    assert!(missing[0].starts_with("all.yaml:1: missing field `volume`"), "{missing:?}");
}

#[test]
fn files_that_disappear_or_appear_are_each_one_change() {
    let root = temp_folder("appear");
    std::fs::create_dir_all(root.join("prefabs")).unwrap();
    let file = root.join("prefabs/box.yaml");
    std::fs::write(&file, "name: Box\n").unwrap();
    let mut assets = Assets::new(&root);
    assets.load("prefabs/box").unwrap();
    assert!(assets.load("prefabs/ball").is_err()); // asked for, but not there
    assert_eq!(assets.take_changed(), Vec::<String>::new());

    std::fs::remove_file(&file).unwrap();
    assert_eq!(assets.take_changed(), ["prefabs/box.yaml"]);
    assert_eq!(assets.take_changed(), Vec::<String>::new()); // not again every half second

    std::fs::write(root.join("prefabs/ball.yaml"), "name: Ball\n").unwrap();
    assert_eq!(assets.take_changed(), ["prefabs/ball.yaml"]);
}

#[test]
fn the_watcher_reloads_while_frames_run() {
    let root = temp_folder("watch");
    std::fs::create_dir_all(root.join("settings/inputs")).unwrap();
    let file = root.join("settings/inputs/input.yaml");
    std::fs::write(&file, "bindings:\n  jump: [space]\n").unwrap();
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins);
    app.world.insert_resource(Assets::new(&root));
    let jump_with = |app: &mut App, key: &str| {
        app.world.resource_mut::<RawInput>().down = [key.to_string()].into();
        app.frame(1.0 / 60.0);
        app.world.resource::<ActionState>().is_down("jump")
    };
    assert!(jump_with(&mut app, "space"));
    edit_file(&file, "bindings:\n  jump: [w]\n", 10);
    for _ in 0..31 {
        app.frame(1.0 / 60.0); // half a second passes
    }
    assert!(jump_with(&mut app, "w"));
    assert!(!jump_with(&mut app, "space"));
}
