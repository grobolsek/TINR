[Game](README.md)

# Running and checking

## Running

| Command                                          | |
|--------------------------------------------------|-|
| `cargo run -p tinr_game`                         | play |
| `cargo run -p tinr_game -- --level room`         | play another level: `levels/room.yaml` |
| `cargo run -p tinr_game -- --check`              | check the data files and exit |
| `cargo check-map`                                | check that the map can be played (see [Building the map](data/levels/building-the-map.md)); `cargo check-map --level room` for another level |
| `cargo run -p tinr_game -- --headless --frames 600` | run without a window, print a checksum |
| `cargo run -p tinr_game -- --frames 40 --keys "a@1-30" --screenshot out.png` | hold A for frames 1–30, save frame 40 |
| `--seed 7`                                       | a different random seed |
| `--aim x,y`                                      | put the mouse at that point |

In the game (the keys are in [`settings/inputs/input.yaml`](data/settings/inputs/input.md)):

| Key | |
|-----|-|
| P | pause, and go on |
| R | start the level again |
| 0 (the number row) | show or hide the colliders, and the ways of the enemies that have a Pathfinder. Only with [`extends: [dev]`](data/settings/inputs/input.md#keys-for-development) |
| 9 (the number row) | show or hide how many frames a second are drawn, counted over half a second. Also only with `extends: [dev]` |

## Checking and hot reload

- `cargo run -p tinr_game -- --check` checks every file and exits:
  `88 files checked, 0 mistakes`. Every mistake is printed as `file:line: what`.
- The game checks everything at startup too, and prints the mistakes in the terminal.
- While the game runs, saving any YAML file in `game/data/` reloads the data and restarts
  the room. If the new data has a mistake, it is printed and the game keeps
  the old data.
- Saving only a PNG does not reload: save its atlas YAML too.

Unknown keys and unknown fields are mistakes, not ignored, so a typo like
`colour:` is reported at its line with the fields that do exist.
