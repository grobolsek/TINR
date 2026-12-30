[Game](../../README.md) › [Components](components.md)

# Runner: runs and jumps, following its Intent

```yaml
Runner:
  run_speed: 260
  ground_accel: 2400
  air_accel: 1400
  jump_speed: 700
  jump_buffer: 0.1
  fast_fall: 2400
  air_jumps: 0
```

Every field is required.

| Field          | |
|----------------|-|
| `run_speed`    | top running speed, pixels per second |
| `ground_accel` | how fast that speed is reached (and lost) on the ground |
| `air_accel`    | the same in the air |
| `jump_speed`   | upward speed when a jump starts. One jump goes up about jump_speed² / (2 · [`gravity`](../constants/constants.md)) = 136 px. |
| `jump_buffer`  | seconds: a jump asked for this long before landing still happens |
| `fast_fall`    | extra pull down while falling fast in the air |
| `air_jumps`    | how many times it can jump again before it lands: 1 is a double jump (the player and the hunter), 0 none |

It runs the way [`Intent.dir.x`](intent.md) says. Jumping and falling fast are asked for
from outside: for the player by the keys (`Input.jump`, and `fast_fall` held,
only on the `PlayerControlled` entity), for enemies by their [`Brain`](brain.md).

Jumps in the air are there again as soon as it stands on something. Among enemies
only those with a [`Pathfinder`](pathfinder.md) use them: the others ask for a jump
only on the ground, so `air_jumps` changes nothing for them.

Needs `Transform`, `Velocity`, `Intent`, `Grounded`, `Collider` and `Body` on
the same entity.
