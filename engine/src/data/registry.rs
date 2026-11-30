//! The registry: the components and relationships a data file may name. A
//! type is registered once, by name; a prefab can then say `Collider: {radius: 8}`
//! or `relations: [OwnedBy]`, and the registry turns the name into the type.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy_ecs::prelude::*;
use bevy_ecs::relationship::Relationship;
use serde::de::DeserializeOwned;

use crate::data::de::from_data;
use crate::data::tree::{Data, DataError, Key, Loc};

/// A component read from data once, then copied onto every entity spawned from it.
pub trait Template: Send + Sync {
    fn insert_into(&self, entity: &mut EntityWorldMut);
}

/// Any component that can be cloned is a template of itself.
impl<T: Component + Clone> Template for T {
    fn insert_into(&self, entity: &mut EntityWorldMut) {
        entity.insert(self.clone());
    }
}

/// Reads one component type from data.
type BuildFn = fn(&Data) -> Result<Arc<dyn Template>, DataError>;

fn build<T: Component + Clone + DeserializeOwned>(
    data: &Data,
) -> Result<Arc<dyn Template>, DataError> {
    Ok(Arc::new(from_data::<T>(data)?))
}

/// Puts a relationship to `target` on an entity: `OwnedBy(target)`, say.
pub type RelateFn = fn(&mut EntityWorldMut, Entity);

fn relate<R: Relationship>(entity: &mut EntityWorldMut, target: Entity) {
    entity.insert(<R as Relationship>::from(target));
}

#[derive(Resource, Default)]
pub struct Registry {
    /// Sorted by name, so "known: ..." lists come out the same on every run.
    components: BTreeMap<String, BuildFn>,
    relations: BTreeMap<String, RelateFn>,
}

impl Registry {
    /// `registry.component::<Collider>("Collider")`: data can now say `Collider: {...}`.
    pub fn component<T: Component + Clone + DeserializeOwned>(&mut self, name: &str) -> &mut Self {
        self.components.insert(name.to_string(), build::<T>);
        self
    }

    /// `registry.relation::<OwnedBy>("OwnedBy")`: data can now say `relations: [OwnedBy]`.
    pub fn relation<R: Relationship>(&mut self, name: &str) -> &mut Self {
        self.relations.insert(name.to_string(), relate::<R>);
        self
    }

    /// The relationship named in data, or an error that lists the known ones.
    pub fn relation_named(&self, name: &str, loc: &Loc) -> Result<RelateFn, DataError> {
        self.relations.get(name).copied().ok_or_else(|| {
            let known: Vec<&str> = self.relations.keys().map(String::as_str).collect();
            DataError::new(loc, format!("unknown relation '{name}' (known: {})", known.join(", ")))
        })
    }

    /// Reads the component that `key` names. An unknown name is reported at
    /// the key, with the names that are known; a bad field at its own line.
    pub fn build(&self, key: &Key, data: &Data) -> Result<Arc<dyn Template>, DataError> {
        let Some(build) = self.components.get(&key.name) else {
            let known: Vec<&str> = self.components.keys().map(String::as_str).collect();
            let msg = format!("unknown component '{}' (known: {})", key.name, known.join(", "));
            return Err(DataError::new(&key.loc, msg));
        };
        build(data).map_err(|e| {
            let e = e.at(&data.loc);
            DataError { msg: format!("{}: {}", key.name, e.msg), ..e }
        })
    }
}
