//! The game: everything specific to this game lives here, as one plugin.
//!
//! A small platformer room. What is in it is data: game/data/levels/room.yaml
//! and game/data/prefabs; the keys are in game/data/input.yaml. Save a change to
//! any of them while the game runs and the room restarts with it. The rules (how
//! things run, jump and hold weapons, how the circle is dragged) are Rust, below.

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
        app.register_component::<Runner>("Runner");
        app.register_component::<Facing>("Facing");
        app.register_component::<Circle>("Circle");
        app.register_component::<Hand>("Hand");
        app.register_component::<Weapon>("Weapon");
        app.register_component::<Enemy>("Enemy");
        app.register_component::<Health>("Health");
        app.register_component::<Respawns>("Respawns");
        app.world.init_resource::<Score>();
        app.world.init_resource::<StartLevel>();
        app.add_systems(phase::Startup, start_room);
        app.add_systems(phase::Update, show_score);
        // After player_intent: the Intent is this tick's, and a jump pressed this
        // tick is already waiting.
        app.add_systems(
            phase::Decide,
            (
                drag,
                player_fast_fall.after(player_intent),
                move_runner.after(player_fast_fall),
                turn_to_intent.after(player_intent),
                face_sprite.after(turn_to_intent),
                hold_weapon.after(turn_to_intent),
            ),
        );

        let mut bus = app.world.resource_mut::<EventBus>();
        bus.observe("DataReloaded", restart_room);
        bus.observe("Input.jump", buffer_jump);
        bus.observe("Hit", weapon_hits);
        bus.observe("Input.attack", start_attack);
        bus.observe("Killed", count_kill);
        bus.observe("Killed", spawn_next);
    }
}

// ---- the level --------------------------------------------------------------

/// game/data, found from this crate's folder when it is compiled, so that
/// `cargo run` works from any directory.
pub fn data_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data")
}

/// The level the game plays: "ruins" is levels/ruins.yaml. "room" unless
/// something (main.rs) sets another one.
#[derive(Resource, Debug, Clone)]
pub struct StartLevel(pub String);

impl Default for StartLevel {
    fn default() -> Self {
        Self("room".into())
    }
}

/// On everything the level spawned, so that it can be cleared.
#[derive(Component)]
pub struct FromLevel;

/// System (Startup): spawn the room from its level file.
fn start_room(world: &mut World) {
    let level = world.resource::<StartLevel>().0.clone();
    match load_level(world, &level) {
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
    world.resource_mut::<Score>().points = 0; // a new room, a new score
    start_room(world);
}

// ---- the player -------------------------------------------------------------

/// The player: the entity the keys steer. A marker: how it moves is in Runner
/// and Facing, which enemies can have too.
#[derive(Component, Debug, Clone, Default, Deserialize)]
pub struct Player;

/// An enemy. A marker for now: AI and health come later.
#[derive(Component, Debug, Clone, Default, Deserialize)]
pub struct Enemy;

/// How something runs and jumps, following its Intent: the player, walking
/// enemies. Every setting comes from data; none has a default, so leaving one
/// out is reported.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Runner {
    /// Top running speed, in pixels per second.
    pub run_speed: f32,
    /// How fast it is reached (or lost), on the ground and in the air.
    pub ground_accel: f32,
    pub air_accel: f32,
    /// Upward speed at the start of a jump. The highest jump is about
    /// jump_speed² / (2 · GRAVITY) = 136 px (a few less with fixed ticks).
    pub jump_speed: f32,
    /// A jump asked for this long before landing still happens, in seconds.
    pub jump_buffer: f32,
    /// Extra pull down while fast_falling in the air, in pixels per second².
    pub fast_fall: f32,
    /// Counts down a jump that was asked for but could not happen yet. Set by
    /// input (the player) or AI; state, not a setting, so it is not in data.
    #[serde(skip)]
    pub jump_left: f32,
    /// Pull down harder this tick, if in the air. Set by input (the player) or
    /// AI; state, so it is not in data.
    #[serde(skip)]
    pub fast_falling: bool,
}

/// Which way something looks: below 0 is left; 0 (the default) and above is
/// right. `Facing: {}` in data, or `Facing: {dir: -1}` to start looking left.
#[derive(Component, Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Facing {
    pub dir: f32,
}

/// Handler for "Input.jump": remember the press, so one just before landing counts.
fn buffer_jump(world: &mut World, ev: &mut GameEvent) {
    if let Some(mut runner) = ev.target.and_then(|e| world.get_mut::<Runner>(e)) {
        runner.jump_left = runner.jump_buffer;
    }
}

/// System (Decide): the player's fast_fall key asks its Runner to fall faster.
/// The only place a Runner is steered by the keyboard; AI sets fast_falling itself.
fn player_fast_fall(
    actions: Res<ActionState>,
    mut runners: Query<&mut Runner, With<PlayerControlled>>,
) {
    for mut runner in &mut runners {
        runner.fast_falling = actions.is_down("fast_fall");
    }
}

/// System (Decide): run towards the speed the Intent asks for, jump if a jump is
/// waiting and it stands on something, fall faster while fast_falling.
fn move_runner(
    time: Res<Time>,
    mut runners: Query<(&mut Runner, &Intent, &mut Velocity, &Grounded)>,
) {
    let dt = time.dt as f32;
    for (mut runner, intent, mut vel, grounded) in &mut runners {
        let accel = if grounded.on_ground { runner.ground_accel } else { runner.air_accel };
        vel.v.x = move_towards(vel.v.x, intent.dir.x * runner.run_speed, accel * dt);

        if runner.jump_left > 0.0 && grounded.on_ground {
            vel.v.y = -runner.jump_speed;
            runner.jump_left = 0.0;
        } else {
            runner.jump_left = (runner.jump_left - dt).max(0.0);
        }

        if !grounded.on_ground && runner.fast_falling {
            vel.v.y += runner.fast_fall * dt;
        }
    }
}

/// System (Decide): anything with an Intent looks the way it last wanted to go.
fn turn_to_intent(mut lookers: Query<(&Intent, &mut Facing)>) {
    for (intent, mut facing) in &mut lookers {
        if intent.dir.x != 0.0 {
            facing.dir = intent.dir.x.signum(); // no input keeps the last direction
        }
    }
}

/// System (Decide, after turn_to_intent): a picture looks the way its entity faces.
fn face_sprite(mut q: Query<(&Facing, &mut Sprite)>) {
    for (facing, mut sprite) in &mut q {
        sprite.flip_x = facing.dir < 0.0;
    }
}

/// Where a character holds things: on the holder (the player, later enemies),
/// for a holder facing right. Its children with a Weapon are held here; the
/// holder also needs a Facing.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hand {
    /// Where the hand is, relative to the holder's center, in pixels.
    pub pos: Vec2,
    /// Degrees; 0 points what it holds to the right, negative turns it up.
    pub angle: f32,
}

/// Something held in a hand: a child of an entity with a Hand.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weapon {
    /// Where the weapon's middle is, measured from the hand, when the hand's
    /// angle is 0 and the holder faces right. Default [0, 0]: the middle is in the hand.
    #[serde(default)]
    pub center: Vec2,
    /// Taken from the Health of what it hits, while thrusting. Default 1.
    #[serde(default = "one")]
    pub damage: f32,
    /// How far a thrust pushes it out along its direction, in the holder's
    /// pixels. Default 0: it does not thrust.
    #[serde(default)]
    pub reach: f32,
    /// How long a thrust takes, out and back, in seconds. Default 0.25.
    #[serde(default = "quarter")]
    pub thrust_time: f32,
    /// Seconds left of the current thrust; 0 when not thrusting. State, not in data.
    #[serde(skip)]
    pub thrust_left: f32,
}

/// 1: serde's default for a single field must be a function.
fn one() -> f32 {
    1.0
}

/// 0.25, for the same reason.
fn quarter() -> f32 {
    0.25
}

/// How far out a thrust is: 0 at the start, 1 halfway, 0 again at the end.
fn thrust_out(weapon: &Weapon) -> f32 {
    if weapon.thrust_left <= 0.0 || weapon.thrust_time <= 0.0 {
        return 0.0;
    }
    let done = 1.0 - weapon.thrust_left / weapon.thrust_time; // 0..1 through the thrust
    (done * std::f32::consts::PI).sin()
}

/// Handler for "Input.attack": every weapon the attacker holds starts a thrust,
/// unless it is already in one.
fn start_attack(world: &mut World, ev: &mut GameEvent) {
    let Some(holder) = ev.target else { return };
    let Some(children) = world.get::<Children>(holder) else { return };
    let children: Vec<Entity> = children.iter().collect();
    for child in children {
        if let Some(mut weapon) = world.get_mut::<Weapon>(child) {
            if weapon.thrust_left == 0.0 {
                weapon.thrust_left = weapon.thrust_time;
            }
        }
    }
}

/// How much it can take: the player, enemies, anything breakable.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Health {
    /// What is left; at 0 or below the entity is despawned.
    pub hp: f32,
    /// The most it can have (for healing and health bars later).
    pub max: f32,
}

/// Handler for "Hit": a thrusting weapon that starts touching something with
/// Health takes its damage off; at 0 hp it fires "Killed" on that thing and
/// despawns it, with its children.
/// Hit fires on both entities of a contact; only the weapon's side does anything.
fn weapon_hits(world: &mut World, ev: &mut GameEvent) {
    let Some(weapon) = ev.target else { return };
    let thrusting = world.get::<Weapon>(weapon).filter(|w| w.thrust_left > 0.0);
    let Some(damage) = thrusting.map(|w| w.damage) else { return };
    let Some(other) = ev.get("other").as_entity() else { return };
    let Some(mut health) = world.get_mut::<Health>(other) else { return };
    health.hp -= damage;
    let (hp, dead) = (health.hp, health.hp <= 0.0);
    let text = format!("{} hits {}: {hp} hp left", label(world, weapon), label(world, other));
    world.resource_mut::<Log>().info(text);
    if dead {
        // Before the despawn, so handlers can still look at what was killed.
        fire(world, GameEvent::new("Killed").on(other).with("by", weapon));
        world.despawn(other); // its children (its spear) go with it
    }
}

// ---- points -----------------------------------------------------------------

/// Points: one for every enemy killed. Starts again with the room.
#[derive(Resource, Debug, Default)]
pub struct Score {
    pub points: u32,
}

/// Handler for "Killed": an enemy killed is a point.
fn count_kill(world: &mut World, ev: &mut GameEvent) {
    let Some(killed) = ev.target else { return };
    if world.get::<Enemy>(killed).is_none() {
        return; // the player dying is no point
    }
    let mut score = world.resource_mut::<Score>();
    score.points += 1;
    let text = format!("+1 point ({})", score.points);
    world.resource_mut::<Log>().info(text);
}

/// System (Update): the score on screen.
fn show_score(score: Res<Score>, mut hud: ResMut<Hud>) {
    hud.lines = vec![format!("Points: {}", score.points)];
}

/// System (Decide, after turn_to_intent): every weapon is held in its parent's
/// Hand, turned by the hand's angle around it, and mirrored when the holder
/// faces left. The entity sits at the weapon's middle, so a centred Collider and
/// the Sprite line up; the Sprite's offset turns and mirrors with it.
fn hold_weapon(
    time: Res<Time>,
    holders: Query<(&Hand, &Facing)>,
    mut weapons: Query<(&mut Weapon, &ChildOf, &mut Transform, &mut Sprite)>,
) {
    let dt = time.dt as f32;
    for (mut weapon, child_of, mut t, mut sprite) in &mut weapons {
        let Ok((hand, facing)) = holders.get(child_of.parent()) else { continue };
        weapon.thrust_left = (weapon.thrust_left - dt).max(0.0);
        let out = weapon.reach * thrust_out(&weapon); // a thrust pushes it out along itself
        let side = if facing.dir < 0.0 { -1.0 } else { 1.0 };
        let angle = hand.angle.to_radians();
        // The weapon's middle, facing right: `center` (plus the thrust) turned by
        // the angle, from the hand.
        let held = hand.pos + Vec2::from_angle(angle).rotate(weapon.center + Vec2::new(out, 0.0));
        t.pos = Vec2::new(held.x * side, held.y); // facing left mirrors it
        t.rot = angle * side; // and turns the other way
        sprite.flip_x = side < 0.0;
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

/// On an enemy: when it is killed, a new one comes in at `at`, which comes back
/// in the same way. An enemy without it stays dead.
#[derive(Component, Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Respawns {
    pub at: Vec2,
}

/// Handler for "Killed": a new enemy comes in, if the killed one Respawns.
fn spawn_next(world: &mut World, ev: &mut GameEvent) {
    let Some(killed) = ev.target else { return };
    let Some(respawns) = world.get::<Respawns>(killed).cloned() else { return };
    match spawn_prefab(world, "enemies/red", Some(respawns.at)) {
        Ok(e) => {
            world.entity_mut(e).insert((FromLevel, respawns));
        }
        Err(e) => world.resource_mut::<Log>().error(e.to_string()),
    }
}
