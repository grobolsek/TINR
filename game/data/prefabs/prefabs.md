[Game](../../README.md) › [Data](../../README.md#data)

# Prefabs: `prefabs/<path>.yaml`

A template for an entity. `prefabs/world/box.yaml` is named `world/box`.

```yaml
extends: world/solid        # start from another prefab
name: box                   # shown in the log; default: the file name
components:                 # merged over what the parent has, field by field
  Collider: {shape: rect, size: [80, 120], layer: World}
  Sprite: {shape: rect, size: [80, 120], color: [150, 105, 60]}
remove: [Velocity]          # drop a component the parent has
children:                   # prefabs spawned with this one
  - prefab: items/spear
    components: {Sprite: {layer: 0}}   # optional changes for this child
    relations: [OwnedBy]               # optional; default [ChildOf]
```

| Key          | What it does |
|--------------|--------------|
| `extends`    | another prefab to start from. Its components and children are kept; this file's components are merged over them. Prefabs that extend each other in a circle are a mistake. |
| `name`       | the entity's name, for the log. Default: the parent's name, or the file name. |
| `components` | the components, by name (see [Components](../docs-components/components.md)). With `extends`, only the fields written here change. |
| `remove`     | names of components from the parent to leave out. |
| `children`   | other prefabs spawned together with this one, each with `prefab`, and optional `components` and `relations`. |

**Children** are `ChildOf` the new entity by default: they move, turn and scale
with it, and are despawned with it. Their `Transform` is relative to the parent.
`relations` can name other relationships instead (see [Relations](#relations)).

## Relations

Children use these names in `relations:`.

| Name         | When the target is despawned | |
|--------------|-------------------------------|-|
| `ChildOf`    | despawned too                 | the default: moves with the target, Transform relative to it |
| `OwnedBy`    | despawned too                 | belongs to it (an inventory item), but does not move with it |
| `Instigator` | kept, only the link goes      | who caused it (who threw a spear) |

More: [Characters](characters/characters.md), for the player and the enemies.
