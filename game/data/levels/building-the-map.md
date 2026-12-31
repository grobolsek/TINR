[Game](../../README.md) › [Data](../../README.md#data) › [Levels](levels.md)

# Building the map: `levels/ruins.yaml`

The pieces are in `prefabs/ruins/`. They have `Transform.scale` 4, so their sizes
are in art pixels, and one of those is 4 units of the world.

| Piece | |
|-------|-|
| `ground`, `rock` | rock with and without moss on top, as big as `size` says. `at` is its middle |
| `ledge`, `ledge_short`, `block_mossy`, `table`, `steps`, `overhang`, `bridge`, `plank`, `rope_bridge` | things to stand on. `at` is the middle of the solid part |
| `road` | one flat top over several pieces of the same height, 1 unit higher than they are. Without it a runner can trip where two of them meet |
| `unseen` | solid but not drawn, for what you stand on in a big picture |
| `cave_wall` | the back wall of a cave: hides the sky, stops nobody |
| `scenery/...` | only to look at. `at` is its foot (`stalactites`, `chain_garland`: its top) |
| `far/...` | the background, with `Parallax` |

- One jump goes 130 units up: steps of 112 (28 art pixels) are comfortable. The
  widest is about 200; 160 is comfortable. The player and the hunter can jump a second
  time in the air, to about 260 up; red and golden enemies cannot.
- Let pieces of rock overlap by about 10 art pixels: their sides are ragged.
- An enemy goes 34 above its ground: half its height, and a bit to land. Hunters do best
  where there are many ledges, throwers where they can see far.

After a change, `cargo check-map` tells whether the map can still be played. It
puts the player on every place it can get to, tries walks and jumps from there
with the real physics (without enemies), and prints, with the position to look
for in the level:

| | |
|-|-|
| `TRAP`   | there is no way back to the start from there; it also says from where one gets into it |
| `FALLS`  | the player can fall out of the map there |
| `CRACK`  | the player is squeezed there between two solids: close the gap, or make it wider than the player (32) |
| `NOBODY` | there is room to stand on it, but nobody can get there |
| `TRIPS`  | a runner is stopped where two solids of the same height meet: put a `road` over them |
| `hard`   | only a hint: very few of the jumps it tried get there |

It jumps only once per try, never a second time in the air, and it never dashes. So a
place that takes a double jump or a [dash](../docs-components/dash.md) is reported as
`NOBODY`, or as a `TRAP` if that is the only way out.

`ok` in every line means there is nothing to do. It takes some ten seconds on
`ruins`, and its exit code is 1 if there is something.
