//! Input actions. settings/inputs/input.yaml turns raw keys into named actions (ActionState);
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

/// The folder of the input files, in the data folder.
pub const INPUTS: &str = "settings/inputs";
/// The one that is used, without ".yaml". The others only count if it extends them.
const MAIN: &str = "input";

/// Which keys trigger which action, from settings/inputs/input.yaml in the data folder.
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

/// Reads settings/inputs/`file`.yaml with everything it extends, without using it yet.
pub fn read_bindings(
    world: &mut World,
    file: &str,
) -> Result<BTreeMap<String, Vec<String>>, DataError> {
    let mut actions = BTreeMap::new();
    add_bindings(&mut world.resource_mut::<Assets>(), file, &mut Vec::new(), &mut actions)?;
    Ok(actions)
}

/// Adds the bindings of `file` to `actions`, after those of the files it extends. An
/// action that is in several of them has the keys of all. `reading`: the files that led
/// here, to notice when they go in a circle.
fn add_bindings(
    assets: &mut Assets,
    file: &str,
    reading: &mut Vec<String>,
    actions: &mut BTreeMap<String, Vec<String>>,
) -> Result<(), DataError> {
    if let Some(start) = reading.iter().position(|f| f == file) {
        let circle = [&reading[start..], &[file.to_string()]].concat().join(" -> ");
        return Err(DataError { loc: None, msg: format!("inputs go in a circle: {circle}") });
    }
    let data = assets.load(&format!("{INPUTS}/{file}"))?;
    data.map_of("an input file", &["bindings", "extends"])?;
    if data.get("bindings").or(data.get("extends")).is_none() {
        return Err(DataError::new(&data.loc, format!("{file}.yaml needs 'bindings'")));
    }

    if let Some(extends) = data.get("extends") {
        reading.push(file.to_string());
        // A list, or only one name.
        for other in extends.as_list().unwrap_or(std::slice::from_ref(extends)) {
            let name = other.str("extends")?;
            let name = name.strip_suffix(".yaml").unwrap_or(name);
            add_bindings(assets, name, reading, actions).map_err(|e| e.at(&other.loc))?;
        }
        reading.pop();
    }
    if let Some(bindings) = data.get("bindings") {
        for (action, keys) in bindings.map("bindings")? {
            let all = actions.entry(action.name.clone()).or_default();
            for key in keys.list(&action.name)? {
                let key = key.str("key")?.to_string();
                if !all.contains(&key) {
                    all.push(key);
                }
            }
        }
    }
    Ok(())
}

/// System (Startup), and handler for "DataReloaded": load the bindings. With a
/// mistake in the file, it is logged and the old bindings stay. Without the file there
/// are no actions.
fn reload_bindings(world: &mut World) {
    if !world.resource::<Assets>().exists(&format!("{INPUTS}/{MAIN}")) {
        world.resource_mut::<InputBindings>().actions.clear();
        return;
    }
    match read_bindings(world, MAIN) {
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
