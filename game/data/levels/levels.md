[Game](../../README.md) › [Data](../../README.md#data)

# Levels: `levels/<name>.yaml`

A list of prefabs to spawn. The game loads `levels/ruins.yaml`; `--level room`
loads `levels/room.yaml` instead (the test room, which the tests use too).

```yaml
spawns:
  - {prefab: player, at: [-250, 100]}
  - {prefab: world/box, at: [150, 200]}
  # change components for this one spawn only:
  - {prefab: world/platform, at: [0, 0], components: {Sprite: {color: [200, 0, 0]}}}
```

| Key          | Required | What it does |
|--------------|----------|--------------|
| `prefab`     | yes      | the prefab's path under `prefabs/`, without `.yaml` |
| `at`         | no       | where to spawn it; sets `Transform.pos` |
| `size`       | no       | `[width, height]`: how big it is. Sets the size of its Sprite and of its Collider, whichever it has, so what you see and what you hit are the same |
| `components` | no       | changes merged over the prefab's components, field by field |

Every entry is checked before anything is spawned: one mistake spawns nothing.
On the same Sprite layer, what is further down in the list is drawn on top.

More: [Coordinates and units](coordinates.md), for what goes in `at`, and
[Building the map](building-the-map.md), for the pieces of `ruins` and `cargo check-map`.
