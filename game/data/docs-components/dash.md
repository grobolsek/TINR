[Game](../../README.md) › [Components](components.md)

# Dash: a short, fast move the way it faces

```yaml
Dash: {dash_range: 200, dash_time: 0.2, dash_cooldown: 2}
```

Every field is required. Without the component there is no dash.

| Field           | |
|-----------------|-|
| `dash_range`    | how far it gets, in pixels |
| `dash_time`     | how long that takes, in seconds, rounded to whole ticks. The speed is dash_range / dash_time = 1000 pixels per second. |
| `dash_cooldown` | seconds from the start of a dash until the next one can start |

It goes the way [`Facing`](facing.md) looks when it starts; turning halfway changes nothing.
It works on the ground and in the air. While dashing it does not fall, but it can jump.
After the dash it is no faster than its [`Runner`](runner.md) runs.

With [`Iframes`](iframes.md) nothing hurts it until the dash is over. It still bumps into
enemies: it does not go through them.

A dash is asked for from outside: for the player by the key (`Input.dash`). One asked for
too early, before the cooldown is over, is forgotten. Enemies never ask for one, and a
[`Pathfinder`](pathfinder.md) does not know about it.

Needs `Runner`, `Facing` and `Velocity` on the same entity.
