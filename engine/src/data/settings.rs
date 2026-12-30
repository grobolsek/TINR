//! Settings: a resource that is read from one data file of its own, for numbers that
//! belong to the whole game and not to an entity. The game says which type is in which
//! file: `app.register_settings::<Rules>("rules")`. Every system can then ask for
//! `Res<Rules>`, and saving the file while the game runs changes it.

use bevy_ecs::prelude::*;
use serde::de::DeserializeOwned;

use crate::assets::server::Assets;
use crate::data::de::from_data;
use crate::data::tree::DataError;
use crate::events::bus::EventBus;
use crate::runtime::app::{App, phase};
use crate::runtime::log::Log;

/// Looks for mistakes in a settings file, without using it yet.
type CheckFn = fn(&mut World, &str) -> Result<(), DataError>;

/// Every settings file, by path without ".yaml", and what checks it.
#[derive(Resource, Default)]
pub struct SettingsFiles(pub Vec<(String, CheckFn)>);

/// The systems that read the settings at the start (Startup). What needs them there
/// comes `.after(LoadSettings)`.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LoadSettings;

fn read<T: DeserializeOwned>(world: &mut World, path: &str) -> Result<T, DataError> {
    let data = world.resource_mut::<Assets>().load(path)?;
    from_data(&data)
}

fn check<T: DeserializeOwned>(world: &mut World, path: &str) -> Result<(), DataError> {
    read::<T>(world, path).map(|_| ())
}

/// See App::register_settings.
pub(crate) fn register<T: Resource + DeserializeOwned>(app: &mut App, path: &str) {
    app.world.resource_mut::<SettingsFiles>().0.push((path.to_string(), check::<T>));

    let file = path.to_string();
    let load = move |world: &mut World| match read::<T>(world, &file) {
        Ok(settings) => world.insert_resource(settings),
        // There is nothing to go on with: a game without its rules is none.
        Err(e) => panic!("the game cannot start without its settings: {e}"),
    };
    app.add_systems(phase::Startup, load.in_set(LoadSettings));

    let file = path.to_string();
    let mut bus = app.world.resource_mut::<EventBus>();
    bus.observe("DataReloaded", move |world, _| match read::<T>(world, &file) {
        Ok(settings) => world.insert_resource(settings),
        Err(e) => world.resource_mut::<Log>().error(e.to_string()), // the old ones stay
    });
}
