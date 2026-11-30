//! The game: everything specific to this game lives here, as one plugin.
//!
//! A small platformer room. What is in it is data: game/data/levels/room.yaml
//! and game/data/prefabs; the keys are in game/data/input.yaml. Save a change to
//! any of them while the game runs and the room restarts with it. The rules (how
//! the player runs and jumps, how the circle is dragged) are Rust, below.

use std::path::PathBuf;

use serde::Deserialize;
use tinr_engine::input::actions::player_intent;
use tinr_engine::prelude::*;

/// Pull down, in pixels per second².
pub const GRAVITY: f32 = 1800.0;
/// The fastest anything falls, in pixels per second.
pub const MAX_FALL: f32 = 900.0;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.world.insert_resource(Assets::new(data_folder()));
        app.world.insert_resource(Gravity::down(GRAVITY).with_max_fall(MAX_FALL));
        app.world.insert_resource(DebugDraw { hitboxes: true });
        app.register_component::<Player>("Player");
        app.register_component::<Circle>("Circle");
        app.add_systems(phase::Startup, start_room);
        // After player_intent: a jump pressed this tick is already waiting.
        app.add_systems(phase::Decide, (drag, move_player.after(player_intent)));

        let mut bus = app.world.resource_mut::<EventBus>();
        bus.observe("DataReloaded", restart_room);
        bus.observe("Input.jump", buffer_jump);
    }
}

// ---- the level --------------------------------------------------------------

/// game/data, found from this crate's folder when it is compiled, so that
/// `cargo run` works from any directory.
pub fn data_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data")
}

/// On everything the level spawned, so that it can be cleared.
#[derive(Component)]
pub struct FromLevel;

/// System (Startup): spawn the room from its level file.
fn start_room(world: &mut World) {
    match load_level(world, "room") {
        Ok(spawned) => {
            for e in spawned {
                world.entity_mut(e).insert(FromLevel);
            }
        }
        Err(e) => world.resource_mut::<Log>().error(e.to_string()),
    }
}

/// Handler for "DataReloaded": the room again, from the new data.
fn restart_room(world: &mut World, _: &mut GameEvent) {
    let spawned: Vec<Entity> =
        world.query_filtered::<Entity, With<FromLevel>>().iter(world).collect();
    for e in spawned {
        world.despawn(e); // children too
    }
    start_room(world);
}

// ---- the player -------------------------------------------------------------

/// How the player moves. Every number comes from prefabs/player.yaml; none has
/// a default, so leaving one out is reported.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Player {
    /// Top running speed, in pixels per second.
    pub run_speed: f32,
    /// How fast it is reached (or lost), on the ground and in the air.
    pub ground_accel: f32,
    pub air_accel: f32,
    /// Upward speed at the start of a jump. The highest jump is about
    /// jump_speed² / (2 · GRAVITY) = 136 px (a few less with fixed ticks).
    pub jump_speed: f32,
    /// A jump pressed this long before landing still happens, in seconds.
    pub jump_buffer: f32,
    /// Extra pull down while fast_fall is held in the air, in pixels per second².
    pub fast_fall: f32,
    /// Counts down a jump that was pressed but could not happen yet. State, not
    /// a setting, so it is not in data.
    #[serde(skip)]
    pub jump_left: f32,
}

/// Handler for "Input.jump": remember the press, so one just before landing counts.
fn buffer_jump(world: &mut World, ev: &mut GameEvent) {
    if let Some(mut player) = ev.target.and_then(|e| world.get_mut::<Player>(e)) {
        player.jump_left = player.jump_buffer;
    }
}

/// System (Decide): run towards the speed the Intent asks for, jump if a jump is
/// waiting and the player stands on something, fall faster while fast_fall is held.
fn move_player(
    time: Res<Time>,
    actions: Res<ActionState>,
    mut players: Query<(&mut Player, &Intent, &mut Velocity, &Grounded)>,
) {
    let dt = time.dt as f32;
    for (mut player, intent, mut vel, grounded) in &mut players {
        let accel = if grounded.on_ground { player.ground_accel } else { player.air_accel };
        vel.v.x = move_towards(vel.v.x, intent.dir.x * player.run_speed, accel * dt);

        if player.jump_left > 0.0 && grounded.on_ground {
            vel.v.y = -player.jump_speed;
            player.jump_left = 0.0;
        } else {
            player.jump_left = (player.jump_left - dt).max(0.0);
        }

        if !grounded.on_ground && actions.is_down("fast_fall") {
            vel.v.y += player.fast_fall * dt;
        }
    }
}

/// `from` moved towards `to` by at most `step`.
fn move_towards(from: f32, to: f32, step: f32) -> f32 {
    if (to - from).abs() <= step { to } else { from + step * (to - from).signum() }
}

// ---- the draggable circle ---------------------------------------------------

/// The circle you drag. `grab` is where the mouse holds it (circle position
/// minus mouse position), or None when it is not being dragged.
#[derive(Component, Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Circle {
    #[serde(skip)]
    pub grab: Option<Vec2>,
}

/// System (Decide): the circle follows the mouse while the drag action is held.
fn drag(
    actions: Res<ActionState>,
    mut circles: Query<(&mut Circle, &mut Transform, &mut Velocity, &Sprite)>,
) {
    for (mut circle, mut t, mut vel, sprite) in &mut circles {
        if !actions.is_down("drag") {
            circle.grab = None;
            continue;
        }
        if circle.grab.is_none() && t.pos.distance(actions.aim) <= sprite.radius * t.scale {
            circle.grab = Some(t.pos - actions.aim);
        }
        if let Some(offset) = circle.grab {
            t.pos = actions.aim + offset;
            vel.v = Vec2::ZERO;
        }
    }
}
