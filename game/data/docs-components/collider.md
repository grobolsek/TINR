[Game](../../README.md) › [Components](components.md)

# Collider: what it touches

```yaml
Collider: {shape: rect, size: [32, 64], layer: Player}
Collider: {shape: circle, radius: 36, layer: World}
Collider: {shape: plane, normal: [0, -1], layer: World}
Collider: {shape: rect, size: [20, 10], layer: PlayerWeapon, mask: [Enemy], sensor: true}
```

| Field    | Default   | |
|----------|-----------|-|
| `shape`  | required  | `rect`, `circle` or `plane` |
| `size`   | -         | required for `rect`: width and height, above 0 |
| `radius` | -         | required for `circle`, above 0 |
| `normal` | -         | required for `plane`: the direction out of the solid side. A floor is `[0, -1]`, a left wall `[1, 0]`. A plane is an endless wall through the entity's position. |
| `layer`  | `Default` | what it is: any name you choose (`Player`, `World`, `Enemy`...) |
| `mask`   | `[*]`     | the layers it touches; `*` is all. Two colliders touch only if each one's mask has the other's layer. |
| `sensor` | `false`   | a sensor reports contacts but never pushes or is pushed (pickups, weapon hitboxes) |

The shape is centered on the entity and turns and scales with it. The [`toggle_hitboxes`](../settings/inputs/input.md) action
(0) in the game shows the colliders: green with a Body, cyan without, yellow for sensors.
Touching fires the events `Hit` and `HitEnd` on both entities.
