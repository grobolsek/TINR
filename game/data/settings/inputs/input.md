[Game](../../../README.md) › [Data](../../../README.md#data) › [Settings](../settings.md)

# Input: `settings/inputs/input.yaml`

```yaml
extends: [dev]
bindings:
  move_left:  [a, left]
  jump:       [w, up, space]
```

Each action lists the keys that trigger it. Key names are lowercase: `a`–`z`, `key0`–`key9` (the number row),
`space`, `left`, `right`, `up`, `down`, `f1`–`f12`, `mouse_left`, `mouse_right`. Other keys
have macroquad's name for them, also in lowercase: `escape`, `enter`, `tab`, `leftshift`.

## Keys for development

`extends` adds the keys of other files in this folder. `dev.yaml` has those for whoever
makes the game:

```yaml
# settings/inputs/dev.yaml
bindings:
  toggle_hitboxes: [key0]
  toggle_fps:      [key9]
```

Without the line `extends: [dev]` in `input.yaml` these keys do nothing. What is shown at the
start is in the [settings](../settings.md): `show_hitboxes` and `show_fps`.

- It adds and never takes away: an action that is in both files has the keys of both.
- `[dev]`, `[dev.yaml]` and `dev` are the same. With several files, `[dev, more]`, all of them count.
- A file that is extended can extend others. In a circle they are a mistake.
- Every file here is checked for mistakes, also one that nobody extends.

## Actions the code reads

| Action                                         | Used by |
|------------------------------------------------|---------|
| `move_left`, `move_right`, `move_up`, `move_down` | the player's Intent |
| `jump`                                         | `Input.jump` event: the player jumps |
| `fast_fall`                                    | the player's `Runner` falls faster while held in the air |
| `dash`                                         | `Input.dash` event: the player dashes the way it faces |
| `drag`                                         | drags the Circle |
| `attack`                                       | the player attacks with what it holds |
| `throw`                                        | the player throws what it holds at the mouse |
| `pause`                                        | stops the game, and lets it go on. What is pressed in between is forgotten |
| `restart`                                      | starts the level again, also while paused or when the player is dead |
| `toggle_hitboxes`                              | shows or hides the colliders; works every frame, even while paused |
| `toggle_fps`                                   | shows or hides how many frames a second are drawn; also while paused |

Any other action name is allowed: it fires `Input.<name>` on the player when
pressed, for game code to listen to.
