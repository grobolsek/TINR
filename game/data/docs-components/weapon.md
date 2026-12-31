[Game](../../README.md) › [Components](components.md)

# Weapon: something held in a hand

```yaml
Weapon: {center: [7, 0], damage: 1, throw_speed: 900}
```

| Field    | |
|----------|-|
| `center` | default `[0, 0]`: where the weapon's middle is, measured from the hand, at angle 0 facing right |
| `damage` | default `1`: taken from the `Health` of what it hits |
| `throw_speed` | default `0`, it cannot be thrown: how fast it flies, in pixels per second |

**Attacking.** The `attack` action (left click) plays the holder's `attack`
animation, which moves the hand and the weapon with it. The player turns to the side
the mouse is on. Clicking again during it does nothing.

**Hitting.** In the animation's [`hit_frames`](../animations/animations.md), everything its Collider touches that has a
`Health` loses `damage` hp, once per attack (and the log says
`spear#12 hits red#9: 2 hp left`). It does not matter whether the weapon was
already inside it when the attack began. Something solid and static between the
middles of the holder and the target blocks the hit. Who it can hit is set by the
Collider's `layer` and `mask`: the player's spear is `PlayerWeapon` with mask
`[Enemy]`; an enemy changes its sword to `EnemyWeapon` with mask `[Player]`, and its `damage` to
0.5 (half a heart), in its `children:` entry. A weapon never hits its own holder, and does nothing while
its holder is not attacking. Right after a hit the player cannot be hurt again
([`Iframes`](iframes.md)).

**Throwing.** The `throw` action (right click) plays the holder's `throw`
animation; in its `release_frame` the weapon leaves the hand and flies at the
mouse (an enemy's: see [Thrower](thrower.md)). How much it falls on the way is the `gravity_scale`
of its own `Body`. It hurts the first one it can hit and drops there. Off walls and
ceilings it falls down, and it sticks only in the ground, so that it can be reached.
The hand is empty until its thrower goes there (70 px is near enough): no attack, no
throw. Nobody else can pick it up. These numbers are in the
[constants](../constants/constants.md#throwing). After 5 seconds in the air (it fell out of the
map), or when it lands in a gap too low for the thrower to get to, it is back in the
hand.

The weapon must be a child of an entity with a [`Hand`](hand.md) (in the holder's
`children:`). Every tick its middle is put at `Hand.pos + center`, turned
around the hand by `Hand.angle`, and mirrored when the holder faces left; its
own `Transform` is overwritten. A weapon only describes itself, so any weapon
fits in any hand.

The entity sits at the weapon's **middle**, not at the hand, so a Collider
(always centred on the entity) covers the weapon. `Sprite.offset` only says
where the picture sits around that middle. For the spear, with 2x pixels:

- the shaft runs along row 17 from pixel 1 to 30: middle (15.5, 17), size 30 × 3
  → `Collider: {shape: rect, size: [60, 6], ...}`
- the grip is at (12, 17): middle − grip = (3.5, 0) → `center: [7, 0]`
- the tile's center (16, 16) − middle = (0.5, -1) → `Sprite: {offset: [1, -2]}`
