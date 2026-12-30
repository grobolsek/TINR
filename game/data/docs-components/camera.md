[Game](../../README.md) › [Components](components.md)

# Camera: what the window shows

```yaml
Camera: {dead_zone: [60, 140], speed: 7, offset: [0, -50], bounds: [0, -1520, 13312, 1440]}
```

| Field       | Default  | |
|-------------|----------|-|
| `dead_zone` | `[0, 0]` | the player can move around in a box this big before the camera moves, so it does not bob with every jump |
| `speed`     | `6`      | how quickly it catches up; higher is quicker |
| `offset`    | `[0, 0]` | it looks at this point, measured from the player |
| `bounds`    | none     | `[left, top, right, bottom]`: the window never shows anything outside |

It follows the `PlayerControlled` entity and starts at it. `prefabs/camera.yaml`
has the settings; the level adds its `bounds`. A level without a camera shows the
world around (0, 0).
