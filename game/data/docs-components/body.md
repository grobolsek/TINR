[Game](../../README.md) › [Components](components.md)

# Body: pushed by collisions

```yaml
Body: {}                                  # moves, mass 1
Body: {static: true}                      # never moves (walls, floor)
Body: {mass: 3, gravity_scale: 0.4, restitution: 0.6}
```

| Field           | Default | |
|-----------------|---------|-|
| `static`        | `false` | never moves, as if its mass were endless |
| `mass`          | `1`     | the heavier body is pushed less |
| `restitution`   | `0`     | bounce: 0 slides along, 1 bounces fully. Of two bodies, the bouncier one decides. |
| `gravity_scale` | `1`     | how strongly it falls: 0 floats, 2 falls twice as fast. Only with a Velocity. |

Without a Body, a Collider only reports contacts. Children are never pushed:
they move with their parent.
