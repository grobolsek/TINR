//! The platform layer: window, frame loop and drawing, with Macroquad.
//! Swapping Macroquad for something else touches only this crate.

use macroquad::prelude::*;
use tinr_engine::bevy_ecs::prelude::*;
use tinr_engine::bevy_ecs::resource::IsResource;
use tinr_engine::graphics::debug::DebugDraw;
use tinr_engine::graphics::sprite::{Shape, Sprite};
use tinr_engine::input::raw::RawInput;
use tinr_engine::physics::collision::collider::{Body, Collider, WorldShape};
use tinr_engine::runtime::app::{App, phase};
use tinr_engine::runtime::determinism::checksum;
use tinr_engine::runtime::log::Log;
use tinr_engine::runtime::time::Time;
use tinr_engine::scene::transform::{GlobalTransform, PrevGlobal};

pub struct Config {
    pub title: String,
    pub window_size: (i32, i32),
    pub fixed_hz: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self { title: "TINR".into(), window_size: (800, 600), fixed_hz: 60 }
    }
}

/// Opens a window, builds the App with `setup`, and runs one `app.frame()` per screen frame.
//
/// `--screenshot out.png` saves the last frame, `--seed S` seeds the Rng,
/// `--headless` runs without a window and prints a summary.
pub fn run(config: Config, setup: impl FnOnce(&mut App) + 'static) {
    let Config { title, window_size: (w, h), fixed_hz } = config;
    let args = Args::parse();
    if args.headless {
        return run_headless(&args, setup);
    }
    let conf = Conf {
        window_title: title.to_string(),
        window_width: w,
        window_height: h,
        ..Default::default()
    };

    macroquad::Window::from_config(conf, async move {
        let mut app = App::with_seed(fixed_hz, args.seed);
        app.world.resource_mut::<Log>().echo = true; // errors show up in the terminal
        app.world.init_resource::<DebugDraw>();
        app.add_systems(phase::Update, toggle_debug);
        app.add_systems(phase::Render, (draw_sprites, draw_hitboxes).chain());
        setup(&mut app);

        let mut frames = 0;

        loop {
            let dt = if args.frames.is_some() { 1.0 / 60.0 } else { get_frame_time() as f64 };
            read_input(&mut app.world);
            app.frame(dt);
            frames += 1;
            if Some(frames) == args.frames {
                if let Some(path) = &args.screenshot {
                    get_screen_data().export_png(path);
                }
                break;
            }
            next_frame().await;
        }
    });
}

/// Copies Macroquad's keyboard and mouse state into the RawInput resource.
fn read_input(world: &mut World) {
    let center = vec2(screen_width(), screen_height()) / 2.0;
    let mut input = world.resource_mut::<RawInput>();
    input.down = get_keys_down().iter().map(key_name).collect();
    input.pressed = get_keys_pressed().iter().map(key_name).collect();
    for (button, name) in [(MouseButton::Left, "mouse_left"), (MouseButton::Right, "mouse_right")] {
        if is_mouse_button_down(button) {
            input.down.insert(name.into());
        }
        if is_mouse_button_pressed(button) {
            input.pressed.insert(name.into());
        }
    }
    let (mx, my) = mouse_position();
    input.mouse = vec2(mx, my) - center;
}

/// KeyCode::Space -> "space", KeyCode::F5 -> "f5", KeyCode::A -> "a".
fn key_name(key: &KeyCode) -> String {
    format!("{key:?}").to_lowercase()
}

/// The same frames, without a window: for tests, CI and checking determinism.
fn run_headless(args: &Args, setup: impl FnOnce(&mut App)) {
    let mut app = App::with_seed(60, args.seed);
    app.world.resource_mut::<Log>().echo = true;
    setup(&mut app);
    let frames = args.frames.unwrap_or(600);
    for _ in 0..frames {
        app.frame(1.0 / 60.0);
    }
    let ticks = app.world.resource::<Time>().tick;
    // bevy keeps each resource (Time, Rng, ...) and each observer as an entity too; skip those.
    let entities = app
        .world
        .query_filtered::<Entity, (Without<IsResource>, Without<Observer>)>()
        .iter(&app.world)
        .count();
    let sum = checksum(&mut app.world);
    println!("{frames} frames, {ticks} ticks, {entities} entities, checksum {sum:016x}");
}

struct Args {
    frames: Option<u32>,
    screenshot: Option<String>,
    seed: u64,
    headless: bool,
}

impl Args {
    fn parse() -> Self {
        let args: Vec<String> = std::env::args().collect();
        let value =
            |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
        Self {
            frames: value("--frames").and_then(|v| v.parse().ok()),
            screenshot: value("--screenshot"),
            seed: value("--seed").and_then(|v| v.parse().ok()).unwrap_or(1),
            headless: args.iter().any(|a| a == "--headless"),
        }
    }
}

fn draw_sprites(time: Res<Time>, sprites: Query<(&GlobalTransform, &PrevGlobal, &Sprite)>) {
    clear_background(Color::from_rgba(30, 32, 40, 255));
    // World origin at the screen center.
    let center = vec2(screen_width(), screen_height()) / 2.0;
    let alpha = time.alpha as f32;

    let mut list: Vec<_> = sprites.iter().collect();
    list.sort_by_key(|(_, _, s)| s.layer);
    for (global, prev, sprite) in list {
        let t = prev.0.unwrap_or(*global).lerp(global, alpha);
        let p = t.pos + center;
        let [r, g, b] = sprite.color;
        let color = Color::from_rgba(r, g, b, 255);
        match sprite.shape {
            Shape::Circle => draw_circle(p.x, p.y, sprite.radius * t.scale, color),
            Shape::Rect => {
                let s = sprite.size * t.scale;
                // offset (0.5, 0.5): p is the center, and the rect turns around it.
                let params = DrawRectangleParams { offset: vec2(0.5, 0.5), rotation: t.rot, color };
                draw_rectangle_ex(p.x, p.y, s.x, s.y, params);
            }
        }
    }
}

/// F3 shows or hides the hitboxes.
fn toggle_debug(input: Res<RawInput>, mut debug: ResMut<DebugDraw>) {
    if input.just_pressed("f3") {
        debug.hitboxes = !debug.hitboxes;
    }
}

/// Collider outlines on top of the sprites, interpolated the same way, so they
/// line up with what is drawn. Green: bodies; cyan: no Body (reports only);
/// yellow: sensors. A plane is a long line with a short tick along its normal.
fn draw_hitboxes(
    debug: Res<DebugDraw>,
    time: Res<Time>,
    colliders: Query<(&GlobalTransform, &PrevGlobal, &Collider, Option<&Body>)>,
) {
    if !debug.hitboxes {
        return;
    }
    let center = vec2(screen_width(), screen_height()) / 2.0;
    let alpha = time.alpha as f32;
    for (global, prev, collider, body) in &colliders {
        let t = prev.0.unwrap_or(*global).lerp(global, alpha);
        let color = match (collider.sensor, body) {
            (true, _) => YELLOW,
            (false, Some(_)) => GREEN,
            (false, None) => SKYBLUE,
        };
        match collider.shape.place(&t) {
            WorldShape::Circle(c) => {
                let p = c.center + center;
                draw_circle_lines(p.x, p.y, c.radius, 1.5, color);
            }
            WorldShape::Rect(r) => {
                let corners = r.corners().map(|c| c + center);
                for i in 0..4 {
                    let (a, b) = (corners[i], corners[(i + 1) % 4]);
                    draw_line(a.x, a.y, b.x, b.y, 1.5, color);
                }
            }
            WorldShape::Plane(p) => {
                let at = p.point + center;
                let along = p.normal.perp() * 10_000.0;
                let (a, b, tick) = (at - along, at + along, at + p.normal * 16.0);
                draw_line(a.x, a.y, b.x, b.y, 1.5, color);
                draw_line(at.x, at.y, tick.x, tick.y, 1.5, color);
            }
        }
    }
}
