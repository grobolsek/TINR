[Game](../../README.md) › [Data](../../README.md#data)

# Constants: `constants/constants.yaml`

The numbers of the rules: what is the same everywhere. What differs from one character or
weapon to the next (how fast it runs, how far it sees) is in its
[prefab](../prefabs/prefabs.md).

```yaml
world:
  gravity: 1800
  max_fall: 900
```

Every number is required, and an unknown name is a mistake, so nothing can be forgotten or
misspelled. Saving the file while the game runs starts the level again with the new numbers.
Distances are in pixels, times in seconds.

## `world`

| Field | |
|-------|-|
| `gravity` | pull down, in pixels per second². Above 0 |
| `max_fall` | the fastest anything falls, in pixels per second |

With another gravity all jumps are different too, so the map may not be playable any more:
`cargo check-map` tells.

## `ai`

How enemies without a [Pathfinder](../docs-components/pathfinder.md) walk and jump.

| Field | |
|-------|-|
| `stop_before_edge` | one that never jumps stops this far before an edge |
| `jump_before_edge` | one that jumps goes nearer, because it gets further from there |
| `same_height` | ground at most this much higher or lower is still the ground it is on |
| `look_around` | it looks at least this far around it, however short its `sight` is |
| `ground_below` | ground this far below its feet is still ground to step on |
| `wall_ahead` | something this near in front of it is in the way |
| `head_room` | but not if it only touches this much of its head |
| `jump_height_used`, `jump_width_used` | how much of its highest and its widest jump it counts on: 1 is all of it, with nothing to spare |
| `first_spot`, `last_spot` | where it looks for a place to land, from and to, in halves of its width |
| `inside_edges` | it checks for room this far out from its middle; 1 is its edge |
| `arrived` | this near to the side it is there, in widths of its body |
| `walk_down` | down to something this near it walks, further it jumps, in widths of its body |
| `turn_back` | it does not jump back to within this of where it came from, in widths of its body |

## `pathfinding`

How a [Pathfinder](../docs-components/pathfinder.md) turns the level into a graph, and
follows its way.

| Field | |
|-------|-|
| `spacing` | spots on the same ground are at most this far apart. Above 0; smaller is more exact, but the level takes longer to load |
| `drop` | how deep it drops at most |
| `same_height` | ground at most this much higher or lower is still the same ground |
| `take_off` | so far to the side of its spot can a jump begin |
| `longest_move` | a single walk, drop or jump that takes longer than this is none |
| `plan_every` | it looks for a new way this often, because the goal moves |

The graph:

| Field | |
|-------|-|
| `edge` | the first and last spot are this far from the edges of the ground |
| `jump_time` | it tries spots as far to the side as it runs in this time. Too short, and it does not find the widest jumps; longer only takes more time to load |
| `spots_tried` | how many spots of every other ground it tries on each side, the nearest ones first |
| `lands_within` | a move has worked if it ends this near its spot: `[to the side, up or down]` |
| `fallen_past` | and has failed this far below it |

Which spot is the nearest to somebody:

| Field | |
|-------|-|
| `height_counts` | up and down counts this many times as much as to the side: the same ground a bit further away is nearer than the ledge above |
| `too_near` | a spot too near to the goal counts as this many `keep_off`s further away |
| `this_side` | how much it prefers the spots on its own side of the goal |
| `last_bit` | it walks on from the last spot if the goal is at most this many `spacing`s away |

Following the way:

| Field | |
|-------|-|
| `arrived` | this near to the side, a step of the way is done |
| `stands_below` | slower than this it counts as standing, and may jump; in pixels per second |
| `keep_off` | it stops this many widths of its body beside the player |

## `throwing`

[Weapons](../docs-components/weapon.md) that are thrown.

| Field | |
|-------|-|
| `longest_throw` | an enemy does not try throws that take longer than this |
| `path_step` | it looks for walls along the way of its throw in steps this long. Above 0 |
| `player_half` | half the height of the player, to know where one in the air lands |
| `arm` | how near a weapon that lies on the ground can be picked up |
| `lost_after` | in the air this long (it fell out of the map), it goes back to its thrower |
| `give_up_after` | on the ground this long, an enemy has it back. The player never does |
| `tumble` | how fast it turns after it hit something, in radians per second |
| `ground_within` | how far below a player in the air an enemy looks for the ground |
| `hit_back`, `hit_up` | off somebody it bounces back with this much of its speed, and up this fast (pixels per second) |
| `wall_bounce` | off a wall it keeps this much of its speed: 0 slides down, 1 comes back as fast |
| `sticks_in` | its tip goes this deep into the ground, at scale 1 |
| `sticks_at` | one that tumbled stands in the ground at this angle, in degrees |
| `reach_above` | one reaches for it this far above the ground |
| `room_step` | it looks for room to stand near the weapon in steps this long. Above 0 |

## `map_check`

For [`cargo check-map`](../levels/building-the-map.md).

| Field | |
|-------|-|
| `comfortable` | what fewer jumps than this get to is reported as `hard` |
| `falling` | whoever has not come to rest after this many ticks is falling out of the map |

## What is not here

- Numbers that nobody chose: the half in ½ · gravity · time², or the 2 between half a width
  and a whole one.
- Half a pixel or one pixel, so that rounding does not matter, and the colors of the ways
  that are drawn with the hitboxes.
- How `cargo check-map` tries the map (which walks and jumps, how finely it looks). That is a
  tool and not a rule of the game; it is in `game/src/level/map_check.rs`.

## A new one

1. a line in `constants.yaml`,
2. a field with the same name in `game/src/constants.rs`,
3. use it: a system asks for `constants: Res<Constants>` and reads `constants.world.gravity`;
   what has the whole `World` reads `world.resource::<Constants>()`.
