[Game](../../README.md) › [Components](components.md)

# Brain: enemy AI

```yaml
Brain: {sight: [350, 180], memory: 1.5, attack_range: 48, wind_up: 0.25, rest: 1.1, jumps: true}
```

It fills the `Intent` and asks for jumps, as the keys do for the player, so it
needs what a character has. Every field is required.

| Field | |
|-------|-|
| `sight` | how far it sees the player to the sides, and up or down, in pixels. Not through walls |
| `memory` | seconds it keeps after the player when it cannot see it any more: near a ledge, the ledge itself hides who stands on it |
| `attack_range` | it stops and attacks when the player is this near to the side, and not standing higher or lower (a [Thrower](thrower.md): when its throw gets there) |
| `wind_up` | seconds it stands still before the attack: the player's time to get away |
| `rest` | seconds from the start of the attack until it does something again: the time to hit back |
| `jumps` | `true`: jumps over gaps and goes up and down steps. `false`: never leaves the ground it stands on. One with a [Pathfinder](pathfinder.md) always jumps |

It is always in one mode:

| Mode | What it does | Until |
|------|--------------|-------|
| `Idle` | stands | it sees the player → `Chase` |
| `Chase` | walks towards the player, as far as there is ground | the player is near → `WindUp`; walking does not get it there → `Jump`; it forgets the player → `Idle` |
| `Jump` | flies to the spot it has picked | it lands → `Chase` |
| `WindUp` | stands still for `wind_up` seconds | then it attacks → `Rest` |
| `Rest` | stands still | `rest` seconds are over → `Chase` or `Idle` |
| `Fetch` | only a Thrower: goes to its sword | it has it again → `Chase` or `Idle` |

**Jumping** (without a Pathfinder). At an edge, in front of a step, or when the player stands higher, it
looks down at spots ahead of it from as high as it can jump, and takes the first
one that it can reach, has room to stand on and is not the player's head. If
there is none it stops there, so it does not jump into pits. How high and far it
gets comes from its `Runner`: with `run_speed` 130 and `jump_speed` 700 it is 112
up and, on the same height, over gaps of 75. It goes down as far as it could jump
up again. It does not plan a way with several jumps: it decides again after every
landing.

For one that only stands there, leave the Brain out.
