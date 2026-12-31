[tinr](../README.md)

# Platform

The window, the keyboard and mouse, and the drawing, with Macroquad. It is the only part
that knows Macroquad: with another library only this one changes. All of it is in
`src/lib.rs`.

The game calls it once, with a function that adds its plugins (`game/src/main.rs`):

```rust
run(config, |app| {
    app.add_plugin(DefaultPlugins).add_plugin(GamePlugin);
});
```

`Config` has the window's title and the number of ticks a second (`fixed_hz`). The size of the
window, vsync, the FPS limit and what is shown over the game are
[settings](../game/data/settings/settings.md): the platform reads them before it opens the
window, and does what they say.

## What it does in every frame

1. It writes which keys are down and where the mouse is into the engine's `RawInput`.
2. It lets the engine compute the frame: `app.frame(dt)`.
3. In the phase `Update` it does what the settings say, if one has changed.
4. In the phase `Render` it draws: first the sprites, then the colliders if they are shown,
   over that the `Hud` (text top-left, pictures top-right), and the frames a second if they
   are shown (top, in the middle).
5. It waits, if there would be more frames a second than `max_fps`.

## Options

They go after `--`: `cargo run -p tinr_game -- --seed 7`.

| Option | |
|--------|-|
| `--check` | only checks the data files; exit code 1 if there is a mistake |
| `--headless` | runs without a window, and prints a checksum of how it ended: the same input gives the same number |
| `--frames 600` | stops after that many frames |
| `--screenshot out.png` | with `--frames`: saves the last frame |
| `--keys "d@1-60 space@30"` | holds D in frames 1 to 60 and presses space in frame 30; a space between the keys |
| `--aim x,y` | puts the mouse at that point of the world |
| `--seed 7` | another seed for the random numbers |

`--level` and `--check-map` are the [game's](../game/running.md).
