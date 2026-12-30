[Game](../../README.md) › [Components](components.md)

# Sprite: what it looks like

A shape (rectangle or circle) or a picture from an atlas.

```yaml
Sprite: {shape: rect, size: [80, 120], color: [150, 105, 60]}
Sprite: {shape: circle, radius: 36, color: [250, 200, 70]}
Sprite: {atlas: chars, region: blue_idle_0, size: [64, 64], layer: 1, offset: [0, -6]}
```

| Field    | Default       | |
|----------|---------------|-|
| `shape`  | `rect`        | `rect` or `circle`; not used for a picture |
| `size`   | `[32, 32]`    | width and height of a rect, and of a picture on screen |
| `radius` | `16`          | radius of a circle |
| `color`  | `[255, 0, 0]` | fill color of the shape; not used for a picture |
| `layer`  | `0`           | higher layers are drawn on top |
| `atlas`  | none          | the [atlas](../atlases/atlases.md) the picture is in (`chars` is `atlases/chars.yaml`) |
| `region` | none          | the picture's name in that atlas |
| `flip_x` | `false`       | draw it mirrored left to right |
| `slice`  | none          | `[left, top, right, bottom]`: fill `size` by repeating the picture instead of stretching it (see below) |
| `offset` | `[0, 0]`      | where it is drawn relative to the entity; turns and scales with it, x is mirrored with `flip_x`. The Collider does not move. |
| `angle`  | `0`           | turns only the picture, in degrees, for one that is not drawn pointing right; mirrored with `flip_x` |

`atlas` and `region` go together: with both, the picture is drawn instead of the
shape. A missing atlas or a region it does not have is reported at startup, with
the regions there are. For pixel art, keep `size` a whole multiple of the
region's size (32 → 64, 96).

**Pictures of any size.** With `slice`, the borders of the picture (in its own
pixels) stay at the edges and what is between them repeats:

```yaml
Sprite: {atlas: ruins, region: ground, size: [400, 90], slice: [8, 16, 8, 4]}
```

This ground keeps its 16 pixels of moss on top and 8 of ragged rock at each side,
however wide it is. `[0, 0, 0, 0]` repeats all of it. `size` is then in the
picture's pixels too, so make it bigger with `Transform.scale`.
