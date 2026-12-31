//! Settings: a resource that is read from one data file of its own, for numbers that
//! belong to the whole game and not to an entity. The game says which type is in which
//! file: `app.register_settings::<Rules>("rules")`. Every system can then ask for
//! `Res<Rules>`, and saving the file while the game runs changes it.
//!
//! With `register_user_settings` a second file can change some of them. It has only what
//! is different, and it does not have to be there.

use bevy_ecs::prelude::*;
use serde::de::DeserializeOwned;

use crate::assets::server::Assets;
use crate::data::de::from_data;
use crate::data::tree::DataError;
use crate::events::bus::EventBus;
use crate::runtime::app::{App, phase};
use crate::runtime::log::Log;
use crate::scene::prefab::merge;

/// Where settings are, as paths without ".yaml".
#[derive(Debug, Clone)]
pub struct Files {
    /// Has all of them.
    all: String,
    /// Has those that whoever plays wants different, if there is such a file.
    user: Option<String>,
}

/// Looks for mistakes in settings files, without using them yet.
type CheckFn = fn(&mut World, &Files) -> Result<(), DataError>;

/// Every settings file, and what checks it.
#[derive(Resource, Default)]
pub struct SettingsFiles(pub Vec<(Files, CheckFn)>);

/// The systems that read the settings at the start (Startup). What needs them there
/// comes `.after(LoadSettings)`.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LoadSettings;

fn read<T: DeserializeOwned>(world: &mut World, files: &Files) -> Result<T, DataError> {
    let mut assets = world.resource_mut::<Assets>();
    let all = assets.load(&files.all)?;
    let settings = from_data(&all)?; // also with a user file: this one has to be complete
    let Some(user) = &files.user else { return Ok(settings) };
    // Asked for even if it is not there: making it while the game runs is then a change.
    let changes = assets.load(user);
    if !assets.exists(user) {
        return Ok(settings);
    }
    let changes = changes?;
    if changes.is_null() {
        return Ok(settings); // nothing in it but comments
    }
    from_data(&merge(&all, &changes))
}

fn check<T: DeserializeOwned>(world: &mut World, files: &Files) -> Result<(), DataError> {
    read::<T>(world, files).map(|_| ())
}

/// See App::register_settings and App::register_user_settings.
pub(crate) fn register<T: Resource + DeserializeOwned>(
    app: &mut App,
    all: &str,
    user: Option<&str>,
) {
    let files = Files { all: all.to_string(), user: user.map(str::to_string) };
    app.world.resource_mut::<SettingsFiles>().0.push((files.clone(), check::<T>));

    let file = files.clone();
    let load = move |world: &mut World| match read::<T>(world, &file) {
        Ok(settings) => world.insert_resource(settings),
        // There is nothing to go on with: a game without its rules is none.
        Err(e) => panic!("the game cannot start without its settings: {e}"),
    };
    app.add_systems(phase::Startup, load.in_set(LoadSettings));

    let mut bus = app.world.resource_mut::<EventBus>();
    bus.observe("DataReloaded", move |world, _| match read::<T>(world, &files) {
        Ok(settings) => world.insert_resource(settings),
        Err(e) => world.resource_mut::<Log>().error(e.to_string()), // the old ones stay
    });
}
