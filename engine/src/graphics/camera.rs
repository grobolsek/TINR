//! The camera: which part of the world the window shows, and how far away things
//! look. Only data and maths: the platform crate draws through the View.
//!
//! ```yaml
//! # prefabs/camera.yaml; a level without a camera shows the world around (0, 0)
//! components:
//!   Camera: {dead_zone: [80, 160], speed: 6, bounds: [0, -1200, 13000, 1300]}
//! ```

use bevy_ecs::prelude::*;
use serde::Deserialize;

use crate::Vec2;
use crate::input::actions::PlayerControlled;
use crate::runtime::app::{App, Plugin, phase};
use crate::runtime::time::Time;
use crate::scene::transform::{GlobalTransform, PrevGlobal, propagate};

/// What the window shows this frame. The platform writes its `size`, the camera
/// writes `center`; drawing and the mouse go through it.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct View {
    /// The world point in the middle of the window; (0, 0) without a camera.
    pub center: Vec2,
    /// How much of the world fits in the window. (0, 0) when there is no window.
    pub size: Vec2,
}

impl View {
    /// Where a world point is seen, measured from the middle of the window.
    /// `factor` is its Parallax; 1 for everything in the game itself.
    pub fn project(&self, pos: Vec2, factor: f32) -> Vec2 {
        (pos - self.center) * factor
    }
}

/// How near something looks. 1 is as near as the game itself, like everything
/// without a Parallax; 0.5 is twice as far, so it moves half as fast when the
/// camera moves; 0 never moves. Its position is where the camera has to be to
/// see it in the middle of the window. Only drawing uses this.
#[derive(Component, Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parallax {
    pub factor: f32,
}

/// Follows the player (the PlayerControlled entity). If a level has several,
/// the first one is used.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Camera {
    /// The player can move around in a box this big before the camera moves.
    pub dead_zone: Vec2,
    /// How quickly it catches up: higher is quicker.
    pub speed: f32,
    /// It looks at this point, measured from the player: [0, -40] shows more of
    /// what is above.
    pub offset: Vec2,
    /// The part of the world it may show: [left, top, right, bottom].
    pub bounds: Option<[f32; 4]>,
    /// Where it looks now; None until its first frame. State, so not in data.
    #[serde(skip)]
    pub at: Option<Vec2>,
}

impl Default for Camera {
    fn default() -> Self {
        Self { dead_zone: Vec2::ZERO, speed: 6.0, offset: Vec2::ZERO, bounds: None, at: None }
    }
}

impl Camera {
    /// Moves it for one frame, with the player at `player`, a window of `size`
    /// and `dt` seconds since the last frame. Returns where it looks now.
    pub fn follow(&mut self, player: Vec2, size: Vec2, dt: f32) -> Vec2 {
        let goal = player + self.offset;
        let at = self.at.unwrap_or(goal); // its first frame: already there
        // The nearest point that still has the player inside the dead zone.
        let target = at.clamp(goal - self.dead_zone / 2.0, goal + self.dead_zone / 2.0);
        // The same share of the way per second, at any frame rate.
        let moved = at.lerp(target, 1.0 - (-self.speed * dt).exp());
        let at = self.bounds.map_or(moved, |bounds| keep_inside(moved, size, bounds));
        self.at = Some(at);
        at
    }
}

/// The nearest point to `at` from which a window of `size` shows nothing outside
/// the bounds; their middle if the window is bigger than they are.
fn keep_inside(at: Vec2, size: Vec2, [left, top, right, bottom]: [f32; 4]) -> Vec2 {
    let axis = |at: f32, size: f32, min: f32, max: f32| {
        if max - min <= size {
            (min + max) / 2.0
        } else {
            at.clamp(min + size / 2.0, max - size / 2.0)
        }
    };
    Vec2::new(axis(at.x, size.x, left, right), axis(at.y, size.y, top, bottom))
}

/// System (Update, after propagate): the camera follows the player, the view
/// follows the camera. Every frame and not every tick, because it is only for
/// looking: the game plays the same whatever the window or the frame rate.
pub fn follow_player(
    time: Res<Time>,
    mut view: ResMut<View>,
    mut cameras: Query<&mut Camera>,
    players: Query<(&GlobalTransform, &PrevGlobal), With<PlayerControlled>>,
) {
    let Some(mut camera) = cameras.iter_mut().next() else {
        view.center = Vec2::ZERO;
        return;
    };
    // Without a player (killed, or not there yet) it stays where it is.
    let Some((now, before)) = players.iter().next() else { return };
    // Where the player is drawn this frame: between the last two ticks.
    let player = before.0.unwrap_or(*now).lerp(now, time.alpha as f32).pos;
    view.center = camera.follow(player, view.size, time.real_dt as f32);
}

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.register_component::<Camera>("Camera");
        app.register_component::<Parallax>("Parallax");
        app.world.init_resource::<View>();
        app.add_systems(phase::Update, follow_player.after(propagate));
    }
}
