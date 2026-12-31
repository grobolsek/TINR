[Game](../../../README.md) › [Data](../../../README.md#data) › [Prefabs](../prefabs.md)

# Characters: `prefabs/characters/base.yaml`

The player and the enemies are the same kind of thing: a character. What every
character has is in `characters/base.yaml` (Transform with scale 1, Velocity,
Intent, Facing, Grounded, Body, a 32 × 64 Collider, Runner, Health). Each one
`extends` it and adds only what is its own:

```yaml
# prefabs/enemies/red.yaml
extends: characters/base
name: red
components:
  Enemy: {}
  Runner: {run_speed: 130}   # merged: the rest comes from the base
  Brain: {sight: [350, 180], memory: 1.5, attack_range: 48, wind_up: 0.25, rest: 1.1, jumps: true}
  Facing: {dir: -1}          # starts looking left
  Collider: {layer: Enemy}   # merged: shape and size come from the base
  Hand: {}
  Sprite: {atlas: chars, region: red_idle_0, size: [64, 64], layer: 1}
children:
  - prefab: items/sword
    components: {Collider: {layer: EnemyWeapon, mask: [Player]}, Weapon: {damage: 0.5}}   # half a heart
```

The player adds `Player`, `PlayerControlled` (the keys fill its Intent),
[`Dash`](../../docs-components/dash.md), [`Iframes`](../../docs-components/iframes.md) (safe
for a moment after a hit, and while dashing), the `Player` collider layer, its hand, its picture and a spear.
A new enemy is a new file in `enemies/` and a line in the level.

There are three, and each thinks in its own way. What makes them different is only
which components they have (besides the [`Brain`](../../docs-components/brain.md) that all three have):

| Prefab | Color | Its own | How it gets at the player |
|--------|-------|---------|---------------------------|
| `enemies/red`     | red    | nothing       | straight at it, with a jump where a single one gets it on |
| `enemies/hunter`  | green  | [`Pathfinder`](../../docs-components/pathfinder.md) | by the quickest way over the whole level, with as many jumps as it takes, also a second one in the air (A*) |
| `enemies/thrower` | golden | [`Thrower`](../../docs-components/thrower.md), `Pathfinder` | throws its sword at where the player is going to be, then has to fetch it |

The other two extend `enemies/red` and change a few numbers and the picture.
