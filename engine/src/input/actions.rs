//! Input actions. input.yaml turns raw keys into named actions (ActionState);
//! the player's actions become its Intent and "Input.<action>" events, once per
//! tick.
//!
//! ```yaml
//! bindings:
//!   move_left: [a, left]
//!   jump: [w, space]
//! ```

use std::collections::{BTreeMap, BTreeSet};

use bevy_ecs::prelude::*;
use serde::Deserialize;

use crate::Vec2;
use crate::assets::server::Assets;
use crate::data::tree::DataError;
use crate::events::bus::{EventBus, FireExt, GameEvent};
use crate::input::raw::RawInput;
use crate::runtime::app::{App, Plugin, phase};
use crate::runtime::log::Log;
use crate::scene::transform::{Velocity, integrate};

/// Which keys trigger which action, from input.yaml at the top of the data folder.
#[derive(Resource, Debug, Default)]
pub struct InputBindings {
    pub actions: BTreeMap<String, Vec<String>>,
}

impl InputBindings {
    /// Whether one of the action's keys was pressed this frame. For things that
    /// run every frame, even while paused (debug keys); gameplay uses ActionState
    /// and the "Input.<action>" events, which ticks see.
    pub fn just_pressed(&self, raw: &RawInput, action: &str) -> bool {
        self.actions.get(action).is_some_and(|keys| keys.iter().any(|k| raw.just_pressed(k)))
    }
}

/// The actions held now, and the ones pressed that no tick has seen yet.
#[derive(Resource, Debug, Default, Clone)]
pub struct ActionState {
    pub down: BTreeSet<String>,
    pub just_pressed: BTreeSet<String>,
    /// Where the mouse points, in world coordinates.
    pub aim: Vec2,
}

impl ActionState {
    pub fn is_down(&self, action: &str) -> bool {
        self.down.contains(action)
    }
}

/// The entity the player steers.
#[derive(Component, Debug, Clone, Default, Deserialize)]
pub struct PlayerControlled;

/// What the entity wants this tick, set by input or AI: a direction to move in
/// (length 0 to 1) and a point to aim at.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Intent {
    pub dir: Vec2,
    pub aim: Vec2,
}

/// How fast Intent moves the entity, in units per second, in any direction
/// (top-down movement). Something that falls or accelerates, like a platformer's
/// player, leaves this out and reads its Intent in a system of its own.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MoveSpeed {
    pub speed: f32,
}

/// Reads input.yaml, without using it yet. Without the file there are no actions.
pub fn read_bindings(world: &mut World) -> Result<BTreeMap<String, Vec<String>>, DataError> {
    let mut assets = world.resource_mut::<Assets>();
    if !assets.exists("input") {
        return Ok(BTreeMap::new());
    }
    let data = assets.load("input")?;
    data.map_of("input.yaml", &["bindings"])?;
    let bindings = data
        .get("bindings")
        .ok_or_else(|| DataError::new(&data.loc, "input.yaml needs 'bindings'"))?;
    let mut actions = BTreeMap::new();
    for (action, keys) in bindings.map("bindings")? {
        let keys: Vec<String> = keys
            .list(&action.name)?
            .iter()
            .map(|key| key.str("key").map(str::to_string))
            .collect::<Result<_, _>>()?;
        actions.insert(action.name.clone(), keys);
    }
    Ok(actions)
}

/// System (Startup), and handler for "DataReloaded": load the bindings. With a
/// mistake in the file, it is logged and the old bindings stay.
fn reload_bindings(world: &mut World) {
    match read_bindings(world) {
        Ok(actions) => world.resource_mut::<InputBindings>().actions = actions,
        Err(e) => world.resource_mut::<Log>().error(e.to_string()),
    }
}

/// System (First, every frame): actions from keys. A press stays in
/// `just_pressed` until a tick takes it, even across frames without a tick.
pub fn read_actions(
    raw: Res<RawInput>,
    bindings: Res<InputBindings>,
    mut actions: ResMut<ActionState>,
) {
    actions.down.clear();
    for (action, keys) in &bindings.actions {
        if keys.iter().any(|k| raw.is_down(k)) {
            actions.down.insert(action.clone());
        }
        if keys.iter().any(|k| raw.just_pressed(k)) {
            actions.just_pressed.insert(action.clone());
        }
    }
    actions.aim = raw.mouse;
}

/// System (Decide): the player's Intent from the held actions, and an
/// "Input.<action>" event on the player for every new press. The first tick
/// after a press takes it, so a press counts once, however many ticks a frame runs.
pub fn player_intent(
    mut actions: ResMut<ActionState>,
    mut players: Query<(Entity, &mut Intent), With<PlayerControlled>>,
    mut commands: Commands,
) {
    let held = |name: &str| if actions.is_down(name) { 1.0 } else { 0.0 };
    let dir =
        Vec2::new(held("move_right") - held("move_left"), held("move_down") - held("move_up"));
    for (player, mut intent) in &mut players {
        intent.dir = dir.normalize_or_zero(); // diagonals are not faster
        intent.aim = actions.aim;
        for action in &actions.just_pressed {
            let ev = GameEvent::new(&format!("Input.{action}")).on(player).with("aim", actions.aim);
            commands.fire(ev);
        }
    }
    actions.just_pressed.clear();
}

/// System (Simulate, before integrate): Velocity from Intent and MoveSpeed.
pub fn apply_intent(mut movers: Query<(&Intent, &MoveSpeed, &mut Velocity)>) {
    for (intent, speed, mut vel) in &mut movers {
        vel.v = intent.dir * speed.speed;
    }
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.register_component::<PlayerControlled>("PlayerControlled");
        app.register_component::<Intent>("Intent");
        app.register_component::<MoveSpeed>("MoveSpeed");
        app.world.init_resource::<InputBindings>();
        app.world.init_resource::<ActionState>();
        app.add_systems(phase::Startup, reload_bindings);
        app.add_systems(phase::First, read_actions);
        app.add_systems(phase::Decide, player_intent);
        app.add_systems(phase::Simulate, apply_intent.before(integrate));
        let mut bus = app.world.resource_mut::<EventBus>();
        bus.observe("DataReloaded", |world, _| reload_bindings(world));
    }
}
