//! Clips, the Animator, and what is reported when an animations file is wrong.

use tinr_engine::graphics::animation::{Animations, Animator, read_animations};
use tinr_engine::prelude::*;
use tinr_engine::scene::level::check_all;

const ATLAS: &str = "image: a.png\nregions:\n  walk_0: [0, 0, 32, 32]\n  walk_1: [32, 0, 32, 32]\n";

/// An animations file with one clip of two frames (0.1 s and 0.2 s), with `more`
/// added to the clip.
fn file(more: &str) -> String {
    let frame = |x: u32, ms: u32| {
        format!("      - {{x: {x}, y: 0, w: 32, h: 32, duration_ms: {ms}, hand_front: [24, 16], hand_back: [8, 16]}}\n")
    };
    let (first, second) = (frame(0, 100), frame(32, 200));
    format!("atlas: a\nanimations:\n  walk:\n    weapon_hand: hand_front\n{more}    frames:\n{first}{second}")
}

fn app(animations: &str) -> App {
    let mut app = App::new(60);
    app.add_plugin(DefaultPlugins);
    let mut assets = app.world.resource_mut::<Assets>();
    assets.add("atlases/a", ATLAS);
    assets.add("animations/a", animations);
    app
}

fn error(animations: &str) -> String {
    read_animations(&mut app(animations).world).unwrap_err().to_string()
}

#[test]
fn a_clip_loops_or_stays_on_its_last_frame() {
    for (looping, at_end) in [(true, 0), (false, 1)] {
        let clips = read_animations(&mut app(&file(&format!("    loop: {looping}\n"))).world).unwrap();
        let walk = &clips["walk"];
        let frames = [0.0, 0.05, 0.15, 0.29, 0.35].map(|t| walk.frame_at(t));
        assert_eq!(frames, [0, 0, 1, 1, at_end]);
        assert_eq!(walk.frames[0].hand, Vec2::new(0.25, 0.0)); // 8 of 32 px right of the middle
    }
}

#[test]
fn an_animator_changes_the_sprite_and_goes_on_when_played_again() {
    let mut app = app(&file("    loop: false\n"));
    let animator = Animator { clips: [("go".into(), "walk".into())].into(), ..Default::default() };
    let e = app.world.spawn((animator, Sprite::default())).id();
    let mut seen = Vec::new();
    for _ in 0..20 {
        app.world.get_mut::<Animator>(e).unwrap().play("go"); // every tick, as game code does
        app.frame(1.0 / 60.0);
        seen.push(app.world.get::<Sprite>(e).unwrap().region.clone().unwrap());
    }
    assert_eq!((seen[0].as_str(), seen[19].as_str()), ("walk_0", "walk_1"));
    assert!(app.world.resource::<Animations>().finished(app.world.get::<Animator>(e).unwrap()));
}

#[test]
fn mistakes_are_reported_with_their_place() {
    let bad = error(&file("    loop: true\n    hit_frames: [2]\n"));
    assert!(bad.starts_with("animations/a.yaml:") && bad.contains("no frame 2"), "{bad}");
    let bad = error(&file("    loop: true\n").replace("walk:", "fly:"));
    assert!(bad.contains("no region 'fly_0'"), "{bad}");
    let bad = error(&file("    loop: true\n").replace("x: 32", "x: 64"));
    assert!(bad.contains("frame 1 is not where the atlas has 'walk_1'"), "{bad}");
    assert!(error("animations: {}\n").contains("'atlas' is missing"));
}

#[test]
fn a_prefab_that_names_a_missing_animation_is_reported() {
    let mut app = app(&file("    loop: true\n"));
    let prefab = "name: p\ncomponents:\n  Animator: {clips: {idle: walk, run: wlak}}\n";
    app.world.resource_mut::<Assets>().add("prefabs/p", prefab);
    let (_, errors) = check_all(&mut app.world);
    let errors: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
    assert_eq!(errors, ["prefabs/p.yaml:3: there is no animation 'wlak'"]);
}
