[Game](../../README.md) › [Components](components.md)

# Facing: looks left or right

```yaml
Facing: {}           # starts looking right
Facing: {dir: -1}    # starts looking left
```

| Field | Default | |
|-------|---------|-|
| `dir` | `0`     | below 0 looks left; 0 and above looks right |

With an `Intent`, it turns to the way the Intent last moved (no input keeps the
last direction). When the player attacks, it turns to the side the mouse is on; a throw
turns its thrower the way it flies. Until that is over it does not turn.

Its `Sprite` gets `flip_x` when looking left, and what it holds in its [`Hand`](hand.md)
is mirrored.
