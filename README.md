# FRI the ninja

A 2D platformer in Rust, with an engine of its own (`tinr`). You are a ninja with a spear,
in a big map of ruins with three kinds of enemies.

```
cargo run -p tinr_game                   # play
cargo run -p tinr_game -- --level room   # the small test room
cargo test --workspace                   # all the tests
```

| Key | |
|-----|-|
| A, D or the arrows | run |
| W, up or space | jump, and once more in the air |
| S or down | fall faster |
| left shift | dash the way you look, also in the air: nothing hurts you meanwhile. Then it takes a while until the next one |
| left click | attack, to the side the mouse is on |
| right click | throw the spear at the mouse; go there to get it back |
| P | pause, and go on |
| R | start the level again |
| 0 (the number row) | show or hide the colliders ([a key for development](game/data/settings/inputs/input.md#keys-for-development)) |
| 9 (the number row) | show or hide the frames a second (a key for development too) |

## The three parts

```
game  ───▶  platform  ───▶  engine
  └────────────────────────────▲
```

An arrow means "uses". The engine knows nothing about the other two.

| Part | In short |
|------|----------|
| [`engine/`](engine/README.md) | everything that is not this game: the frame loop, physics, animations, input, reading the data files. It draws nothing and opens no window |
| [`platform/`](platform/README.md) | the window, the keyboard and mouse, and the drawing, with Macroquad. The only part that would change with another library |
| [`game/`](game/README.md) | this game: the rules in Rust (`game/src/`), and everything there is in YAML (`game/data/`) |

## Where to look

| To... | |
|-------|-|
| run it in other ways, check the files | [Running and checking](game/running.md) |
| change the map | [Building the map](game/data/levels/building-the-map.md) |
| change the player or an enemy, or add one | [Characters](game/data/prefabs/characters/characters.md) |
| change vsync, the FPS limit, fullscreen, also only for yourself | [Settings](game/data/settings/settings.md) |
| change a key | [Input](game/data/settings/inputs/input.md) |
| change gravity and other numbers of the rules | [Constants](game/data/constants/constants.md) |

Every page is next to what it describes; the [game's README](game/README.md) lists them all.

The pictures come from `tinr-assets/`; see [Atlases](game/data/atlases/atlases.md).
