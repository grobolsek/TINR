//! The platform layer: window, frame loop and drawing, with Macroquad.
//! Swapping Macroquad for something else touches only this crate.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use macroquad::prelude::*;
use tinr_engine::bevy_ecs::prelude::*;
use tinr_engine::bevy_ecs::resource::IsResource;
use tinr_engine::graphics::atlas::{Atlases, Region};
use tinr_engine::graphics::camera::{Parallax, View};
use tinr_engine::graphics::debug::{DebugDraw, DebugLines};
use tinr_engine::graphics::hud::Hud;
use tinr_engine::graphics::sprite::{Shape, Sprite, slice_axis};
use tinr_engine::input::actions::InputBindings;
use tinr_engine::input::raw::RawInput;
use tinr_engine::physics::collision::collider::{Body, Collider, WorldShape};
use tinr_engine::runtime::app::{App, phase};
use tinr_engine::runtime::determinism::{Seq, checksum};
use tinr_engine::runtime::log::Log;
use tinr_engine::runtime::time::Time;
use tinr_engine::runtime::user_settings::{UserSettings, UserSettingsPlugin, Vsync};
use tinr_engine::scene::level::check_all;
use tinr_engine::scene::transform::{GlobalTransform, PrevGlobal};

pub struct Config {
    pub title: String,
    pub fixed_hz: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self { title: "TINR".into(), fixed_hz: 60 }
    }
}

/// Builds the App with `setup`, opens a window as the UserSettings say, and runs one
/// `app.frame()` per screen frame.
//
/// `--frames N` stops after N frames of exactly 1/60 s, `--screenshot out.png`
/// saves the last frame, `--seed S` seeds the Rng, `--headless` runs without a
/// window and prints a summary, `--check` only checks the data files.
/// `--keys "d@1-60 space@30"` holds D during frames 1 to 60 and presses Space at
/// frame 30; `--aim x,y` puts the mouse at that point.
pub fn run(config: Config, setup: impl FnOnce(&mut App) + 'static) {
    let Config { title, fixed_hz } = config;
    let args = Args::parse();
    if args.check {
        return check(setup);
    }
    if args.headless {
        return run_headless(&args, fixed_hz, setup);
    }
    let mut app = App::with_seed(fixed_hz, args.seed);
    app.world.resource_mut::<Log>().echo = true; // errors show up in the terminal
    app.world.init_resource::<Textures>();
    app.add_systems(phase::Update, (apply_settings, toggle_debug).chain());
    app.add_systems(phase::Render, (draw_sprites, draw_hitboxes, draw_hud, show_fps).chain());
    setup(&mut app);
    app.add_plugin(UserSettingsPlugin);
    report_data_errors(&mut app.world);
    app.startup(); // before there is a window: it needs the settings

    let conf = window_conf(title, app.world.resource::<UserSettings>());
    macroquad::Window::from_config(conf, async move {
        let mut frames = 0;
        let mut limit = FrameLimit { next: Instant::now() };

        loop {
            let dt = if args.frames.is_some() { 1.0 / 60.0 } else { get_frame_time() as f64 };
            read_input(&mut app.world);
            apply_script(&mut app.world, &args, frames + 1);
            app.frame(dt);
            frames += 1;
            if Some(frames) == args.frames {
                if let Some(path) = &args.screenshot {
                    get_screen_data().export_png(path);
                }
                break;
            }
            limit.wait(app.world.resource::<UserSettings>().max_fps);
            next_frame().await;
        }
    });
}

/// The window that the settings ask for.
fn window_conf(title: String, settings: &UserSettings) -> Conf {
    let [width, height] = settings.window_size;
    // How many turns of the monitor a new picture waits for; -1 is one, but not if it is late.
    let turns = match settings.vsync {
        Vsync::Off => 0,
        Vsync::On => 1,
        Vsync::Adaptive => -1,
    };
    Conf {
        window_title: title,
        window_width: width as i32,
        window_height: height as i32,
        fullscreen: settings.fullscreen,
        platform: macroquad::miniquad::conf::Platform {
            swap_interval: Some(turns),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Keeps the frames from coming faster than max_fps.
struct FrameLimit {
    /// When the next frame may be shown.
    next: Instant,
}

impl FrameLimit {
    /// Waits until then. 0 is no limit.
    fn wait(&mut self, max_fps: u32) {
        if max_fps == 0 {
            return;
        }
        let now = Instant::now();
        std::thread::sleep(self.next.saturating_duration_since(now));
        // From when it should have been, so that waiting a bit too long does not add up.
        // After a freeze from now: what was missed is not made up for.
        self.next = self.next.max(now) + Duration::from_secs_f64(1.0 / max_fps as f64);
    }
}

/// System (Update, every frame): does what the settings say, at the start and when one of
/// them changes. Every reload reads them again, also if another file has changed: only a
/// setting that is different counts, so what was shown or hidden with a key stays.
fn apply_settings(
    settings: Res<UserSettings>,
    mut last: Local<Option<UserSettings>>,
    mut debug: ResMut<DebugDraw>,
    mut log: ResMut<Log>,
) {
    let now = settings.into_inner();
    let before = last.replace(now.clone());
    if before.as_ref().is_none_or(|b| b.show_fps != now.show_fps) {
        debug.fps = now.show_fps;
    }
    if before.as_ref().is_none_or(|b| b.show_hitboxes != now.show_hitboxes) {
        debug.hitboxes = now.show_hitboxes;
    }
    let Some(before) = before else { return }; // the window was opened with the rest
    if before.fullscreen != now.fullscreen {
        set_fullscreen(now.fullscreen);
    }
    if (before.vsync, before.window_size) != (now.vsync, now.window_size) {
        log.info("vsync and window_size change when the game is started again");
    }
}

/// The middle of the window, in pixels: where the View's center is drawn.
fn middle() -> Vec2 {
    vec2(screen_width(), screen_height()) / 2.0
}

/// Copies the window's size into the View, and Macroquad's keyboard and mouse
/// state into the RawInput resource.
fn read_input(world: &mut World) {
    let mut view = world.resource_mut::<View>();
    view.size = vec2(screen_width(), screen_height());
    let looks_at = view.center;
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
    input.mouse = vec2(mx, my) - middle() + looks_at; // the world point under it
}

/// KeyCode::Space -> "space", KeyCode::F5 -> "f5", KeyCode::A -> "a".
fn key_name(key: &KeyCode) -> String {
    format!("{key:?}").to_lowercase()
}

/// The same frames, without a window: for tests, CI and checking determinism. A frame
/// is 1/60 s here too; how many ticks that is depends on `fixed_hz`.
fn run_headless(args: &Args, fixed_hz: u32, setup: impl FnOnce(&mut App)) {
    let mut app = App::with_seed(fixed_hz, args.seed);
    app.world.resource_mut::<Log>().echo = true;
    setup(&mut app);
    app.add_plugin(UserSettingsPlugin);
    report_data_errors(&mut app.world);
    let frames = args.frames.unwrap_or(600);
    for frame in 1..=frames {
        *app.world.resource_mut::<RawInput>() = RawInput::default();
        apply_script(&mut app.world, args, frame);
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

/// Checks every data file before the first frame, so a mistake shows up in the
/// log (and the terminal) at startup, not when the game first needs that file.
fn report_data_errors(world: &mut World) {
    let (_, errors) = check_all(world);
    for e in errors {
        world.resource_mut::<Log>().error(e.to_string());
    }
}

/// `--check`: check the data files and exit, with exit code 1 if anything is wrong.
fn check(setup: impl FnOnce(&mut App)) {
    let mut app = App::new(60);
    setup(&mut app);
    app.add_plugin(UserSettingsPlugin);
    let (checked, errors) = check_all(&mut app.world);
    for e in &errors {
        println!("{e}");
    }
    let plural = if errors.len() == 1 { "" } else { "s" };
    println!("{checked} files checked, {} mistake{plural}", errors.len());
    if !errors.is_empty() {
        std::process::exit(1);
    }
}

/// Scripted input on top of the real input, for demos, screenshots and replays
/// by hand. Frames count from 1.
fn apply_script(world: &mut World, args: &Args, frame: u32) {
    let mut input = world.resource_mut::<RawInput>();
    for k in &args.keys {
        if (k.from..=k.to).contains(&frame) {
            input.down.insert(k.key.clone());
        }
        if k.from == frame {
            input.pressed.insert(k.key.clone());
        }
    }
    if let Some(aim) = args.aim {
        input.mouse = aim;
    }
}

/// One `--keys` entry: "space@30" is pressed at frame 30, "d@1-60" held from 1 to 60.
struct ScriptedKey {
    key: String,
    from: u32,
    to: u32,
}

fn parse_keys(text: &str) -> Vec<ScriptedKey> {
    let parse = |item: &str| {
        let (key, frames) = item.split_once('@')?;
        let (from, to) = match frames.split_once('-') {
            Some((a, b)) => (a.parse().ok()?, b.parse().ok()?),
            None => (frames.parse().ok()?, frames.parse().ok()?),
        };
        Some(ScriptedKey { key: key.to_string(), from, to })
    };
    text.split_whitespace().filter_map(parse).collect()
}

struct Args {
    frames: Option<u32>,
    screenshot: Option<String>,
    seed: u64,
    headless: bool,
    check: bool,
    keys: Vec<ScriptedKey>,
    aim: Option<Vec2>,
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
            check: args.iter().any(|a| a == "--check"),
            keys: value("--keys").map(|v| parse_keys(&v)).unwrap_or_default(),
            aim: value("--aim").and_then(|v| {
                let (x, y) = v.split_once(',')?;
                Some(vec2(x.parse().ok()?, y.parse().ok()?))
            }),
        }
    }
}

/// Every Sprite, the lower layers first; on the same layer, the ones spawned
/// later (further down in the level) are on top.
fn draw_sprites(
    time: Res<Time>,
    view: Res<View>,
    atlases: Res<Atlases>,
    mut textures: ResMut<Textures>,
    sprites: Query<(&GlobalTransform, &PrevGlobal, &Sprite, Option<&Parallax>, &Seq)>,
) {
    // A reload compiled the atlases again: load their images again too.
    if atlases.is_changed() {
        textures.0.clear();
    }
    clear_background(Color::from_rgba(30, 32, 40, 255));
    let alpha = time.alpha as f32;

    let mut list: Vec<_> = sprites.iter().collect();
    list.sort_by_key(|(_, _, sprite, _, seq)| (sprite.layer, **seq));
    for (global, prev, sprite, parallax, _) in list {
        let t = prev.0.unwrap_or(*global).lerp(global, alpha);
        // The offset is mirrored with the picture, then scaled and turned with the entity.
        let mirror = if sprite.flip_x { -1.0 } else { 1.0 };
        let offset = vec2(sprite.offset.x * mirror, sprite.offset.y) * t.scale;
        let seen_at = view.project(t.pos, parallax.map_or(1.0, |p| p.factor));
        // Whole pixels: pictures side by side then never show a gap while the camera moves.
        let p = (middle() + seen_at + Vec2::from_angle(t.rot).rotate(offset)).round();
        let reach = sprite.size.length().max(sprite.radius) * t.scale; // at least its corners
        if (p - middle()).abs().cmpgt(middle() + reach).any() {
            continue; // outside the window
        }
        let named = sprite.atlas.as_deref().zip(sprite.region.as_deref());
        let found = named.and_then(|(atlas, name)| picture(atlas, name, &atlases, &mut textures));
        if let Some((texture, region)) = found {
            draw_picture(&texture, region, p, sprite, &t);
            continue;
        }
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

/// The images that are loaded, by file.
#[derive(Resource, Default)]
struct Textures(HashMap<PathBuf, Texture2D>);

/// The texture and region of the picture `name` in `atlas`, or None if there is none.
/// Each image is loaded once, the first time something needs it.
fn picture(
    atlas: &str,
    name: &str,
    atlases: &Atlases,
    Textures(textures): &mut Textures,
) -> Option<(Texture2D, Region)> {
    let atlas = atlases.compiled.get(atlas)?;
    let region = *atlas.regions.get(name)?;
    let path = atlas.path.as_ref()?;
    if !textures.contains_key(path) {
        let bytes = std::fs::read(path).ok()?;
        let texture = Texture2D::from_file_with_format(&bytes, None);
        texture.set_filter(FilterMode::Nearest); // pixel art stays sharp when scaled
        textures.insert(path.clone(), texture);
    }
    Some((textures[path].clone(), region))
}

/// One region of a texture, as large as the Sprite says, with its center at
/// `center`, turned around that center, and mirrored left to right if flip_x.
fn draw_picture(
    texture: &Texture2D,
    region: Region,
    center: Vec2,
    sprite: &Sprite,
    t: &GlobalTransform,
) {
    let size = sprite.size * t.scale;
    let own_turn = if sprite.flip_x { -sprite.angle } else { sprite.angle }.to_radians();
    let Region { x, y, w, h } = region;
    let whole = Rect::new(x as f32, y as f32, w as f32, h as f32);
    // `at` is the part's top-left corner, measured from the picture's; both unturned.
    let draw_part = |source: Rect, at: Vec2, part: Vec2| {
        let x = if sprite.flip_x { size.x - at.x - part.x } else { at.x };
        let corner = center - size / 2.0 + vec2(x, at.y);
        let params = DrawTextureParams {
            source: Some(source),
            dest_size: Some(part),
            rotation: t.rot + own_turn,
            pivot: Some(center), // every part turns around the picture's center
            flip_x: sprite.flip_x,
            ..Default::default()
        };
        draw_texture_ex(texture, corner.x, corner.y, WHITE, params); // WHITE: no tint
    };
    let Some([left, top, right, bottom]) = sprite.slice.map(|s| s.map(|px| px as f32)) else {
        return draw_part(whole, Vec2::ZERO, size); // stretched to its size
    };
    for row in slice_axis(whole.h, top, bottom, sprite.size.y) {
        for column in slice_axis(whole.w, left, right, sprite.size.x) {
            let (x, y) = (whole.x + column.from, whole.y + row.from);
            let source = Rect::new(x, y, column.len, row.len);
            let (at, part) = (vec2(column.at, row.at), vec2(column.len, row.len));
            draw_part(source, at * t.scale, part * t.scale);
        }
    }
}

/// The Hud, over everything else: its lines top-left, its icons top-right.
fn draw_hud(
    hud: Res<Hud>,
    settings: Res<UserSettings>,
    atlases: Res<Atlases>,
    mut textures: ResMut<Textures>,
) {
    let scale = settings.hud_scale; // everything here is in pixels of art
    // draw_text's y is the text's baseline, so the first line starts at 14, not 0.
    for (i, line) in hud.lines.iter().enumerate() {
        draw_text(line, 6.0 * scale, (14.0 + 12.0 * i as f32) * scale, 14.0 * scale, WHITE);
    }
    // From the corner to the left, so that it does not matter how wide they are.
    let mut right = screen_width() - 6.0 * scale;
    for icon in hud.icons.iter().rev() {
        let found = picture(&icon.atlas, &icon.region, &atlases, &mut textures);
        let Some((texture, Region { x, y, w, h })) = found else { continue };
        let (x, y, w, h) = (x as f32, y as f32, w as f32, h as f32);
        let size = vec2(w, h) * scale;
        let params = DrawTextureParams {
            source: Some(Rect::new(x, y, w, h)),
            dest_size: Some(size),
            ..Default::default()
        };
        draw_texture_ex(&texture, right - size.x, 6.0 * scale, WHITE, params);
        right -= size.x + 2.0 * scale;
    }
}

/// Counts the frames of half a second: the time of a single one jumps around too much
/// to read.
#[derive(Default)]
struct FpsCounter {
    frames: u32,
    /// When it began to count, in seconds since the start.
    since: f64,
    /// What came out of the last count.
    fps: f64,
}

/// How many frames a second are drawn, at the top in the middle. It also counts while it
/// is hidden, so that the number is right as soon as it is shown.
fn show_fps(debug: Res<DebugDraw>, settings: Res<UserSettings>, mut counter: Local<FpsCounter>) {
    counter.frames += 1;
    let now = get_time(); // real time, not the game's: that stands still while paused
    let seconds = now - counter.since;
    if seconds >= 0.5 {
        *counter = FpsCounter { frames: 0, since: now, fps: counter.frames as f64 / seconds };
    }
    if debug.fps {
        let text = format!("{:.0} fps", counter.fps);
        let size = 14.0 * settings.hud_scale;
        let width = measure_text(&text, None, size as u16, 1.0).width;
        draw_text(&text, (screen_width() - width) / 2.0, size, size, WHITE);
    }
}

/// The actions of settings/inputs/dev.yaml: show or hide the hitboxes, and the frames a second.
fn toggle_debug(raw: Res<RawInput>, bindings: Res<InputBindings>, mut debug: ResMut<DebugDraw>) {
    if bindings.just_pressed(&raw, "toggle_hitboxes") {
        debug.hitboxes = !debug.hitboxes;
    }
    if bindings.just_pressed(&raw, "toggle_fps") {
        debug.fps = !debug.fps;
    }
}

/// Collider outlines on top of the sprites, interpolated the same way, so they
/// line up with what is drawn. Green: bodies; cyan: no Body (reports only);
/// yellow: sensors. A plane is a long line with a short tick along its normal.
/// Also the game's DebugLines, and the world position under the mouse: what to
/// write as `at` in a level.
fn draw_hitboxes(
    debug: Res<DebugDraw>,
    lines: Res<DebugLines>,
    time: Res<Time>,
    view: Res<View>,
    colliders: Query<(&GlobalTransform, &PrevGlobal, &Collider, Option<&Body>)>,
) {
    if !debug.hitboxes {
        return;
    }
    let center = middle() - view.center; // where the world's (0, 0) is drawn
    let mouse = Vec2::from(mouse_position());
    let Vec2 { x, y } = mouse - center;
    draw_text(format!("{x:.0}, {y:.0}"), mouse.x + 16.0, mouse.y, 24.0, WHITE);
    for line in &lines.0 {
        let (a, b, [red, green, blue]) = (line.from + center, line.to + center, line.color);
        draw_line(a.x, a.y, b.x, b.y, 3.0, Color::from_rgba(red, green, blue, 255));
    }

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
