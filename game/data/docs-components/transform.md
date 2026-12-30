[Game](../../README.md) › [Components](components.md)

# Transform: where it is

```yaml
Transform: {pos: [0, 20], rot: 0, scale: 1}
```

| Field   | Default  | |
|---------|----------|-|
| `pos`   | `[0, 0]` | position; relative to the parent for a child |
| `rot`   | `0`      | rotation in radians, positive is clockwise |
| `scale` | `1`      | size; scales the [Sprite](sprite.md) and the [Collider](collider.md) |

Every entity that is drawn or collides needs one. `Transform: {}` is enough.
