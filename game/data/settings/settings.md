[Game](../../README.md) › [Data](../../README.md#data)

# Settings: `settings/settings.yaml` and `settings/user.yaml`

What whoever plays can set. None of it changes the rules: those are the
[constants](../constants/constants.md). The keys are in [`inputs/`](inputs/input.md).

```yaml
vsync: on
max_fps: 0
window_size: [800, 600]
fullscreen: false
hud_scale: 2
show_fps: true
show_hitboxes: true
```

| Setting | |
|---------|-|
| `vsync` | whether a new picture waits for the monitor: `on` always, `off` never (the picture can tear), `adaptive` only if the frame is in time |
| `max_fps` | the most frames a second, a whole number; 0 is no limit. With `vsync: on` there are never more than the monitor shows |
| `window_size` | width and height of the window, in pixels. A window manager that places the windows itself does not care |
| `fullscreen` | `true` or `false`. A bigger picture shows more of the map: nothing is made bigger |
| `hud_scale` | above 0: how big the hearts and the text are. Whole numbers look best, because the hearts are pixel art |
| `show_fps` | whether the frames a second are shown at the start; [`toggle_fps`](inputs/input.md#keys-for-development) shows and hides them |
| `show_hitboxes` | the same for the colliders, with `toggle_hitboxes` |

## Your own: `user.yaml`

`settings.yaml` is for everyone and has to have all of them. `user.yaml` is only yours: it is
not in git, and does not have to be there. It has only what you want different:

```yaml
# settings/user.yaml
max_fps: 60
show_hitboxes: false
```

A mistake in either file is reported with its line, like in all the others.

## While the game runs

Saving either file changes the settings at once, and starts the level again, like every data
file. Only `vsync` and `window_size` wait for the next start of the game: they are needed to
open the window. What you showed or hid with a key stays that way until its setting changes.

## Adaptive vsync, G-SYNC and FreeSync

- With `vsync: on` a frame that is a bit late waits for the next turn of the monitor.
  `adaptive` shows it at once: it may tear, but does not stutter. Not every graphics driver
  can do that; if the game does not open with it, use `on`.
- With G-SYNC (NVIDIA) and FreeSync (AMD) the monitor waits for the game instead. They are
  turned on in the system, not here. The game only has to stay a bit below what the monitor
  can do: on one with 144 Hz, `max_fps: 141`.
