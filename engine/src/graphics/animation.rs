//! Animations: clips (rows of atlas pictures with a time each) and the Animator
//! that plays them on a Sprite.
//!
//! ```yaml
//! # animations/<any name>.yaml
//! atlas: chars              # atlases/chars.yaml: frame 2 of blue_run is its region blue_run_2
//! animations:
//!   blue_run:
//!     loop: true
//!     weapon_hand: hand_front
//!     frames:
//!       - {x: 0, y: 160, w: 32, h: 32, duration_ms: 80, hand_front: [22, 16], hand_back: [15, 17], weapon_angle: -10}
//! ```

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use bevy_ecs::prelude::*;
use serde::Deserialize;

use crate::Vec2;
use crate::assets::server::Assets;
use crate::data::de::from_data;
use crate::data::tree::{Data, DataError};
use crate::events::bus::EventBus;
use crate::graphics::atlas::{Atlas, atlas};
use crate::graphics::sprite::Sprite;
use crate::runtime::app::{App, Plugin, phase};
use crate::runtime::log::Log;
use crate::runtime::time::Time;

/// One picture of a clip.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    /// The picture's name in the atlas.
    pub region: String,
    pub secs: f32,
    /// Where the hand that holds the weapon is, from the picture's middle, as a
    /// part of its size: 0.5 is the right (or bottom) edge. Times Sprite.size it
    /// is in the entity's units.
    pub hand: Vec2,
    /// Where the weapon points, in degrees: 0 right, negative up.
    pub angle: Option<f32>,
}

/// One animation.
#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub frames: Vec<Frame>,
    /// Starts again at the end; otherwise it stays on the last frame.
    pub looping: bool,
    /// The frames in which an attack hurts.
    pub hit_frames: Vec<usize>,
    /// The frame in which what is thrown leaves the hand.
    pub release_frame: Option<usize>,
}

impl Clip {
    pub fn length(&self) -> f32 {
        self.frames.iter().map(|f| f.secs).sum()
    }

    /// Which frame shows `time` seconds after the start.
    pub fn frame_at(&self, time: f32) -> usize {
        let mut left = if self.looping { time % self.length() } else { time };
        for (i, frame) in self.frames.iter().enumerate() {
            if left < frame.secs {
                return i;
            }
            left -= frame.secs;
        }
        self.frames.len() - 1
    }
}

/// Every clip, by name ("blue_run"), from all files in animations/.
#[derive(Resource, Debug, Default)]
pub struct Animations {
    pub clips: HashMap<String, Arc<Clip>>,
}

impl Animations {
    /// The clip an Animator plays now and the frame it is at.
    pub fn now(&self, animator: &Animator) -> Option<(&Clip, usize)> {
        let clip = self.clips.get(animator.clips.get(&animator.playing)?)?;
        Some((clip, clip.frame_at(animator.time)))
    }

    /// Whether it has played to the end (never, for a clip that loops).
    pub fn finished(&self, animator: &Animator) -> bool {
        self.now(animator).is_none_or(|(clip, _)| !clip.looping && animator.time >= clip.length())
    }
}

/// Plays clips on the entity's Sprite. `clips` gives each thing it does a clip,
/// so game code says play("run") and every character looks its own way:
/// `Animator: {clips: {idle: blue_idle, run: blue_run}}`.
#[derive(Component, Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Animator {
    pub clips: BTreeMap<String, String>,
    /// What it plays now: a key of `clips`. State, so it is not in data.
    #[serde(skip)]
    pub playing: String,
    /// Seconds since that started. State.
    #[serde(skip)]
    pub time: f32,
}

impl Animator {
    /// Plays `name`; if it already does, it just goes on.
    pub fn play(&mut self, name: &str) {
        if self.playing != name {
            self.restart(name);
        }
    }

    /// Plays `name` from its first frame.
    pub fn restart(&mut self, name: &str) {
        self.playing = name.to_string();
        self.time = 0.0;
    }
}

/// System (Decide): every Animator goes on by a tick and puts its picture on the
/// Sprite. In a tick phase, not per frame, because gameplay reads it (hands, hits).
pub fn animate(
    time: Res<Time>,
    animations: Res<Animations>,
    mut animators: Query<(&mut Animator, &mut Sprite)>,
) {
    for (mut animator, mut sprite) in &mut animators {
        // First, so that for the rest of the tick now() is the frame on the Sprite.
        animator.time += time.dt as f32;
        if let Some((clip, frame)) = animations.now(&animator) {
            let region = &clip.frames[frame].region;
            if sprite.region.as_ref() != Some(region) {
                sprite.region = Some(region.clone());
            }
        }
    }
}

// ---- reading the files --------------------------------------------------------

/// What an animations file may have. Only `atlas` and `animations` are read; the
/// others describe the picture for people and tools.
const KEYS: [&str; 7] =
    ["animations", "atlas", "facing", "ground_y", "image", "tile_size", "weapons"];

/// A clip as written in data.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClipData {
    #[serde(default, rename = "row")]
    _row: u32,
    #[serde(rename = "loop")]
    looping: bool,
    frames: Vec<FrameData>,
    weapon_hand: HandName,
    #[serde(default)]
    hit_frames: Vec<usize>,
    release_frame: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrameData {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    duration_ms: f32,
    hand_front: Vec2,
    hand_back: Vec2,
    weapon_angle: Option<f32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum HandName {
    HandFront,
    HandBack,
}

/// Reads every file in animations/, without using them yet.
pub fn read_animations(world: &mut World) -> Result<HashMap<String, Arc<Clip>>, DataError> {
    let mut clips = HashMap::new();
    for key in world.resource::<Assets>().keys("animations") {
        let data = world.resource_mut::<Assets>().load(&format!("animations/{key}"))?;
        data.map_of("animations file", &KEYS)?;
        let need = |name: &str| {
            data.get(name).ok_or_else(|| DataError::new(&data.loc, format!("'{name}' is missing")))
        };
        let atlas_name = need("atlas")?;
        let atlas =
            atlas(world, atlas_name.str("atlas")?).map_err(|e| e.at(&atlas_name.loc))?;
        for (name, clip) in need("animations")?.map("animations")? {
            let compiled = compile(&name.name, clip, &atlas)?;
            if clips.insert(name.name.clone(), Arc::new(compiled)).is_some() {
                let msg = format!("animation '{}' is in two files", name.name);
                return Err(DataError::new(&clip.loc, msg));
            }
        }
    }
    Ok(clips)
}

/// Checks one clip: it has frames, each takes time and is the atlas's region of
/// that name, and the frames it points at exist.
fn compile(name: &str, data: &Data, atlas: &Atlas) -> Result<Clip, DataError> {
    let wrong = |msg: String| Err(DataError::new(&data.loc, format!("{name}: {msg}")));
    let read: ClipData = from_data(data)?;
    if read.frames.is_empty() {
        return wrong("it needs at least one frame".into());
    }
    let count = read.frames.len();
    if let Some(i) = read.hit_frames.iter().chain(&read.release_frame).find(|i| **i >= count) {
        return wrong(format!("there is no frame {i}: they go from 0 to {}", count - 1));
    }
    let mut frames = Vec::new();
    for (i, f) in read.frames.iter().enumerate() {
        let region = format!("{name}_{i}");
        let Some(r) = atlas.regions.get(&region) else {
            return wrong(format!("the atlas has no region '{region}'"));
        };
        if [r.x, r.y, r.w, r.h] != [f.x, f.y, f.w, f.h] {
            return wrong(format!("frame {i} is not where the atlas has '{region}'"));
        }
        if f.duration_ms <= 0.0 {
            return wrong(format!("frame {i}: duration_ms must be above 0"));
        }
        let hand = match read.weapon_hand {
            HandName::HandFront => f.hand_front,
            HandName::HandBack => f.hand_back,
        };
        let size = Vec2::new(f.w as f32, f.h as f32);
        frames.push(Frame {
            region,
            secs: f.duration_ms / 1000.0,
            hand: hand / size - 0.5,
            angle: f.weapon_angle,
        });
    }
    Ok(Clip {
        frames,
        looping: read.looping,
        hit_frames: read.hit_frames,
        release_frame: read.release_frame,
    })
}

/// Checks an Animator's data: every clip it names is one of `clips`.
pub fn check_animator(
    clips: &HashMap<String, Arc<Clip>>,
    animator: &Data,
) -> Result<(), DataError> {
    let Some(named) = animator.get("clips") else { return Ok(()) }; // reported when it is read
    for (_, clip) in named.map("clips")? {
        let name = clip.str("clip")?;
        if !clips.contains_key(name) {
            return Err(DataError::new(&clip.loc, format!("there is no animation '{name}'")));
        }
    }
    Ok(())
}

/// System (Startup), and handler for "DataReloaded": load the clips. With a
/// mistake in a file, it is logged and the old clips stay.
fn reload_animations(world: &mut World) {
    match read_animations(world) {
        Ok(clips) => world.resource_mut::<Animations>().clips = clips,
        Err(e) => world.resource_mut::<Log>().error(e.to_string()),
    }
}

pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) {
        app.register_component::<Animator>("Animator");
        app.world.init_resource::<Animations>();
        app.add_systems(phase::Startup, reload_animations);
        app.add_systems(phase::Decide, animate);
        let mut bus = app.world.resource_mut::<EventBus>();
        bus.observe("DataReloaded", |world, _| reload_animations(world));
    }
}
