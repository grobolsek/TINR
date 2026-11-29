//! The game: everything specific to this game lives here, as one plugin.
//!
//! A small platformer room: a floor and two walls (planes), a box on the floor
//! a little lower than the highest jump, and a floating platform you can reach
//! from the top of the box. The player is a rectangle: A / D run, W or Space
//! jump, S falls faster. The circle can still be dragged with the mouse.

use tinr_engine::prelude::*;

/// Pull down, in pixels per second².
pub const GRAVITY: f32 = 1800.0;
/// The fastest anything falls, in pixels per second.
pub const MAX_FALL: f32 = 900.0;
/// Top running speed, in pixels per second.
pub const RUN_SPEED: f32 = 260.0;
/// How fast the player reaches (or loses) running speed, on the ground and in the air.
pub const GROUND_ACCEL: f32 = 2400.0;
pub const AIR_ACCEL: f32 = 1400.0;
/// Upward speed at the start of a jump. The highest jump is about
/// JUMP_SPEED² / (2 · GRAVITY) = 136 px (a few less with fixed ticks).
pub const JUMP_SPEED: f32 = 700.0;
/// A jump pressed this long before landing still happens, in seconds.
pub const JUMP_BUFFER: f32 = 0.1;
/// Extra pull down while S is held in the air, in pixels per second².
pub const FAST_FALL: f32 = 2400.0;

/// The room, in world coordinates (the window is 800 x 600, origin in the middle).
pub const FLOOR_Y: f32 = 260.0;
pub const WALL_X: f32 = 380.0;
/// The player's size.
pub const PLAYER_SIZE: Vec2 = Vec2::new(24.0, 40.0);
/// The box on the floor: a little lower than the highest jump.
pub const BOX_HEIGHT: f32 = 120.0;
pub const BOX_X: f32 = 150.0;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.world.insert_resource(Gravity::down(GRAVITY).with_max_fall(MAX_FALL));
        app.add_systems(phase::Startup, spawn_level);
        app.add_systems(phase::First, buffer_jump);
        app.add_systems(phase::Decide, (drag, move_player));
        app.world.insert_resource(DebugDraw { hitboxes: true });
    }
}

// ---- the level --------------------------------------------------------------

/// The player. `jump_buffer` counts down a jump that was pressed but could not
/// happen yet (in the air, or between two ticks).
#[derive(Component, Debug, Default)]
pub struct Player {
    pub jump_buffer: f32,
}

const STONE: [u8; 3] = [70, 74, 90];
const WOOD: [u8; 3] = [150, 105, 60];

fn spawn_level(mut commands: Commands) {
    // A plane only collides; what you see is a rectangle drawn just behind it.
    let wall = |normal: Vec2| (Collider::plane(normal).with_layer("World"), Body::fixed());
    commands
        .spawn((Name::new("floor"), Transform::at(0.0, FLOOR_Y), wall(Vec2::NEG_Y)))
        .with_child((Transform::at(0.0, 20.0), Sprite::rect(800.0, 40.0, STONE)));
    commands
        .spawn((Name::new("left wall"), Transform::at(-WALL_X, 0.0), wall(Vec2::X)))
        .with_child((Transform::at(-10.0, 0.0), Sprite::rect(20.0, 600.0, STONE)));
    commands
        .spawn((Name::new("right wall"), Transform::at(WALL_X, 0.0), wall(Vec2::NEG_X)))
        .with_child((Transform::at(10.0, 0.0), Sprite::rect(20.0, 600.0, STONE)));

    commands.spawn((
        Name::new("circle"),
        Circle::default(),
        Transform::default(),
        Collider::circle(36.0).with_layer("World"),
        Body::dynamic(3.0).with_gravity_scale(0.4).with_restitution(0.6),
        Velocity::default(),
        Sprite::circle(36.0, [250, 200, 70]),
    ));

    let box_size = Vec2::new(80.0, BOX_HEIGHT);
    commands.spawn((
        Name::new("box"),
        Transform::at(BOX_X, FLOOR_Y - BOX_HEIGHT / 2.0),
        Collider::rect(box_size.x, box_size.y).with_layer("World"),
        Body::fixed(),
        Sprite::rect(box_size.x, box_size.y, WOOD),
    ));

    // The floating platform: too high to reach from the floor, reachable from the box.
    commands.spawn((
        Name::new("platform"),
        Transform::at(-60.0, 40.0),
        Collider::rect(160.0, 20.0).with_layer("World"),
        Body::fixed(),
        Sprite::rect(160.0, 20.0, STONE),
    ));

    commands.spawn((
        Name::new("player"),
        Player::default(),
        Transform::at(-250.0, 100.0),
        Velocity::default(),
        Collider::rect(PLAYER_SIZE.x, PLAYER_SIZE.y).with_layer("Player"),
        Body::dynamic(1.0),
        Grounded::default(),
        Sprite::rect(PLAYER_SIZE.x, PLAYER_SIZE.y, [90, 200, 120]),
    ));
}

/// Per frame (First): remember a jump press. Ticks don't line up with frames,
/// so reading the press in Decide could miss it; this also lets a press just
/// before landing count.
fn buffer_jump(input: Res<RawInput>, mut players: Query<&mut Player>) {
    if input.just_pressed("w") || input.just_pressed("space") {
        for mut player in &mut players {
            player.jump_buffer = JUMP_BUFFER;
        }
    }
}

/// Every tick (Decide): run towards the speed A / D ask for, jump if a jump is
/// waiting and the player stands on something, fall faster while S is held.
fn move_player(
    time: Res<Time>,
    input: Res<RawInput>,
    mut players: Query<(&mut Player, &mut Velocity, &Grounded)>,
) {
    let dt = time.dt as f32;
    let dir = input.is_down("d") as i32 - input.is_down("a") as i32;
    for (mut player, mut vel, grounded) in &mut players {
        let accel = if grounded.on_ground { GROUND_ACCEL } else { AIR_ACCEL };
        vel.v.x = move_towards(vel.v.x, dir as f32 * RUN_SPEED, accel * dt);

        if player.jump_buffer > 0.0 && grounded.on_ground {
            vel.v.y = -JUMP_SPEED;
            player.jump_buffer = 0.0;
        } else {
            player.jump_buffer = (player.jump_buffer - dt).max(0.0);
        }

        if !grounded.on_ground && input.is_down("s") {
            vel.v.y += FAST_FALL * dt;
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
#[derive(Component, Default)]
pub struct Circle {
    pub grab: Option<Vec2>,
}

fn drag(
    input: Res<RawInput>,
    mut circles: Query<(&mut Circle, &mut Transform, &mut Velocity, &Sprite)>,
) {
    let down = input.is_down("mouse_left");
    for (mut circle, mut t, mut vel, sprite) in &mut circles {
        if !down {
            circle.grab = None;
            continue;
        }
        if circle.grab.is_none() && t.pos.distance(input.mouse) <= sprite.radius * t.scale {
            circle.grab = Some(t.pos - input.mouse);
        }
        if let Some(offset) = circle.grab {
            t.pos = input.mouse + offset;
            vel.v = Vec2::ZERO;
        }
    }
}
