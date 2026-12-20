//! Prefabs: entity templates in data, compiled once and spawned many times.
//!
//! ```yaml
//! extends: enemies/grunt      # start from another prefab
//! name: Boss
//! components:                 # field by field over the parent's
//!   Sprite: {size: [44, 44], color: [170, 40, 200]}
//! remove: [Velocity]          # drop a component the parent has
//! children:                   # prefabs spawned with it, ChildOf it unless
//!   - prefab: items/blade     #   `relations` says otherwise
//!     components: {Transform: {pos: [20, 0]}}
//! ```

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use bevy_ecs::prelude::*;

use crate::Vec2;
use crate::assets::server::Assets;
use crate::data::registry::{Registry, RelateFn, Template};
use crate::data::tree::{Data, DataError, DataKind, Key};
use crate::scene::transform::Transform;

/// A compiled prefab.
pub struct Prefab {
    pub key: String,
    pub name: String,
    /// Each component's data, merged over the parent's. Sorted by name.
    pub components: BTreeMap<String, (Key, Data)>,
    /// The same components, read once; spawning copies them.
    pub templates: Vec<Arc<dyn Template>>,
    pub children: Vec<ChildSpec>,
}

/// One entry of `children:`.
#[derive(Clone)]
pub struct ChildSpec {
    pub prefab: String,
    /// The relationships from the child to the new entity; ChildOf by default.
    pub relations: Vec<RelateFn>,
    /// Components of the child prefab to change, like a level's overrides.
    pub components: Option<Data>,
}

/// Compiled prefabs, by key.
#[derive(Resource, Default)]
pub struct Prefabs {
    pub compiled: HashMap<String, Arc<Prefab>>,
    /// The prefabs being compiled right now, to catch ones that contain themselves.
    loading: Vec<String>,
}

const KEYS: [&str; 5] = ["children", "components", "extends", "name", "remove"];
const CHILD_KEYS: [&str; 3] = ["components", "prefab", "relations"];

/// The compiled prefab `key` ("enemies/grunt" is prefabs/enemies/grunt.yaml).
/// Compiled on first use; every mistake in it is reported with file and line.
pub fn prefab(world: &mut World, key: &str) -> Result<Arc<Prefab>, DataError> {
    let prefabs = world.resource::<Prefabs>();
    if let Some(prefab) = prefabs.compiled.get(key) {
        return Ok(prefab.clone());
    }
    if let Some(start) = prefabs.loading.iter().position(|k| k == key) {
        let mut circle = prefabs.loading[start..].to_vec();
        circle.push(key.to_string());
        let msg = format!("prefabs go in a circle: {}", circle.join(" -> "));
        return Err(DataError { loc: None, msg });
    }
    let data = world.resource_mut::<Assets>().load(&format!("prefabs/{key}"))?;
    world.resource_mut::<Prefabs>().loading.push(key.to_string());
    let compiled = compile(world, key, &data);
    world.resource_mut::<Prefabs>().loading.pop();
    let prefab = Arc::new(compiled?);
    world.resource_mut::<Prefabs>().compiled.insert(key.to_string(), prefab.clone());
    Ok(prefab)
}

/// The prefab that `data[key]` names. A mistake in finding it is reported here,
/// a mistake inside it at its own file and line.
pub(crate) fn prefab_named(
    world: &mut World,
    data: &Data,
    key: &str,
) -> Result<Arc<Prefab>, DataError> {
    let name =
        data.get(key).ok_or_else(|| DataError::new(&data.loc, format!("'{key}' is missing")))?;
    prefab(world, name.str(key)?).map_err(|e| e.at(&name.loc))
}

fn compile(world: &mut World, key: &str, data: &Data) -> Result<Prefab, DataError> {
    data.map_of("prefab", &KEYS)?;
    let parent = match data.get("extends") {
        Some(_) => Some(prefab_named(world, data, "extends")?),
        None => None,
    };
    let name = match (data.get("name"), &parent) {
        (Some(name), _) => name.str("name")?.to_string(),
        (None, Some(parent)) => parent.name.clone(),
        (None, None) => key.rsplit('/').next().unwrap_or(key).to_string(),
    };

    let mut components = parent.as_ref().map(|p| p.components.clone()).unwrap_or_default();
    if let Some(list) = data.get("components") {
        for (k, v) in list.map("components")? {
            let merged = merged_over(&components, k, v);
            components.insert(k.name.clone(), (k.clone(), merged));
        }
    }
    if let Some(remove) = data.get("remove") {
        for item in remove.list("remove")? {
            let name = item.str("remove")?;
            if components.remove(name).is_none() {
                let have: Vec<&str> = components.keys().map(String::as_str).collect();
                let msg =
                    format!("remove: '{name}' is not in this prefab (it has: {})", have.join(", "));
                return Err(DataError::new(&item.loc, msg));
            }
        }
    }

    let mut children = parent.as_ref().map(|p| p.children.clone()).unwrap_or_default();
    if let Some(list) = data.get("children") {
        for item in list.list("children")? {
            children.push(compile_child(world, item)?);
        }
    }

    let registry = world.resource::<Registry>();
    let templates =
        components.values().map(|(k, v)| registry.build(k, v)).collect::<Result<_, _>>()?;
    Ok(Prefab { key: key.to_string(), name, components, templates, children })
}

fn compile_child(world: &mut World, item: &Data) -> Result<ChildSpec, DataError> {
    item.map_of("child", &CHILD_KEYS)?;
    // Compiling the child now finds its mistakes, and a child that contains its parent.
    let child = prefab_named(world, item, "prefab")?;
    let components = item.get("components").cloned();
    if let Some(overrides) = &components {
        build_overrides(world, &child, overrides)?;
    }
    let registry = world.resource::<Registry>();
    let relations = match item.get("relations") {
        Some(list) => list
            .list("relations")?
            .iter()
            .map(|r| registry.relation_named(r.str("relations")?, &r.loc))
            .collect::<Result<_, _>>()?,
        None => vec![registry.relation_named("ChildOf", &item.loc)?],
    };
    Ok(ChildSpec { prefab: child.key.clone(), relations, components })
}

/// Reads per-spawn changes like `{Sprite: {color: [255, 0, 0]}}`, each merged over
/// the prefab's own data for that component.
pub(crate) fn build_overrides(
    world: &World,
    prefab: &Prefab,
    overrides: &Data,
) -> Result<Vec<Arc<dyn Template>>, DataError> {
    let registry = world.resource::<Registry>();
    overrides
        .map("components")?
        .iter()
        .map(|(k, v)| registry.build(k, &merged_over(&prefab.components, k, v)))
        .collect()
}

/// A component's data over what `components` has for it, if anything.
pub(crate) fn merged_over(
    components: &BTreeMap<String, (Key, Data)>,
    key: &Key,
    data: &Data,
) -> Data {
    match components.get(&key.name) {
        Some((_, base)) => merge(base, data),
        None => data.clone(),
    }
}

/// `over` on top of `base`, field by field: a mapping in both is merged, anything
/// else is replaced. The result keeps `over`'s lines, so errors point at the override.
pub fn merge(base: &Data, over: &Data) -> Data {
    let (DataKind::Map(base_entries), DataKind::Map(over_entries)) = (&base.kind, &over.kind)
    else {
        return over.clone();
    };
    let mut entries = base_entries.clone();
    for (k, v) in over_entries {
        match entries.iter_mut().find(|(old, _)| old.name == k.name) {
            Some(entry) => *entry = (k.clone(), merge(&entry.1, v)),
            None => entries.push((k.clone(), v.clone())),
        }
    }
    Data { kind: DataKind::Map(entries), loc: over.loc.clone() }
}

/// Spawns a prefab now, with a Name; `at` sets its position. Returns the new entity.
pub fn spawn_prefab(world: &mut World, key: &str, at: Option<Vec2>) -> Result<Entity, DataError> {
    spawn_prefab_with(world, key, at, None)
}

/// Spawns a prefab with some of its components changed, then its children.
/// `overrides` is a mapping like `{Sprite: {color: [255, 0, 0]}}`.
pub fn spawn_prefab_with(
    world: &mut World,
    key: &str,
    at: Option<Vec2>,
    overrides: Option<&Data>,
) -> Result<Entity, DataError> {
    let prefab = prefab(world, key)?;
    // Everything is read before anything is spawned: a mistake spawns nothing.
    let changed = match overrides {
        Some(overrides) => build_overrides(world, &prefab, overrides)?,
        None => Vec::new(),
    };
    let mut entity = world.spawn(Name::new(prefab.name.clone()));
    for template in prefab.templates.iter().chain(&changed) {
        template.insert_into(&mut entity); // a changed component replaces the prefab's
    }
    if let Some(at) = at {
        match entity.get_mut::<Transform>() {
            Some(mut t) => t.pos = at,
            None => {
                entity.insert(Transform::from_pos(at));
            }
        }
    }
    let id = entity.id();
    for child in &prefab.children {
        let c = spawn_prefab_with(world, &child.prefab, None, child.components.as_ref())?;
        let mut c = world.entity_mut(c);
        for relate in &child.relations {
            relate(&mut c, id);
        }
    }
    Ok(id)
}
