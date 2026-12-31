[tinr](../README.md)

# Game

This game: the rules are Rust, in `src/`; what there is, where it is and what it looks like
is YAML, in `data/`.

## Rules

| Folder in `src/` | |
|------------------|-|
| `characters/` | what the player and the enemies share: running, jumping, turning, which animation plays; and the player's dash |
| `combat/` | hands, weapons, health, the safe moment after a hit; every kind of attack is in `attacks/` (`melee`, `throwing/`) |
| `ai/` | how enemies decide what to do; finding the way with A* is in `pathfinding/` |
| `level/` | loading the level, points, the hearts on screen, enemies that come back, pause and restart, `check-map` |
| `constants.rs` | the numbers of all these rules, read from `data/constants/` |

Every folder has a `plugin.rs` that adds its parts to the game, and says in what order its
systems run.

The player and the enemies are moved by the same code. Only what they want comes from
somewhere else:

```
keys (player)  ──┐
                 ├──▶  Intent  ──▶  Runner, Facing, Animator  ──▶  physics
Brain (enemy)  ──┘
```

More: [Characters](data/prefabs/characters/characters.md).

## Data

```
data/
├── constants/          the numbers of the rules: gravity, how long a throw takes...
├── levels/             what is spawned, and where
├── prefabs/            entity templates
│   ├── camera.yaml     follows the player through a level bigger than the window
│   ├── characters/     base.yaml: what the player and every enemy have
│   ├── enemies/        enemies (red, hunter, thrower)
│   ├── items/          things characters hold (spear, sword)
│   ├── ruins/          the pieces of the big map, with scenery/ and far/ (background)
│   └── world/          walls, floor, platforms
├── settings/           what whoever plays can set: vsync, FPS limit, fullscreen...
│   ├── user.yaml       only your own changes; not in git
│   └── inputs/         which keys trigger which action; dev.yaml: those for development
├── atlases/            pictures: one PNG plus a YAML that names its parts
├── animations/         frames, their times, hand positions, hit frames
└── docs-components/    a page for every component
```

Each folder has a page that explains its files:

| Page | What the files say |
|------|--------------------|
| [Constants](data/constants/constants.md) | the numbers of the rules |
| [Settings](data/settings/settings.md) | the window, how fast it is drawn, what is shown over the game; your own changes to that |
| [Input](data/settings/inputs/input.md) | which keys trigger which action, also those for development |
| [Levels](data/levels/levels.md) | what is spawned, and where |
| [Prefabs](data/prefabs/prefabs.md) | templates for entities, their children and relations |
| [Atlases](data/atlases/atlases.md) | pictures: the parts of a PNG, by name |
| [Animations](data/animations/animations.md) | frames, their times, hand positions, hit frames |
| [Components](data/docs-components/components.md) | what an entity can be made of, with every field |

Saving one of the files while the game runs starts the level again with it. More:
[Running and checking](running.md).

## More

| Page | |
|------|-|
| [Running and checking](running.md) | all the commands, checking the files for mistakes, hot reload |
| [Characters](data/prefabs/characters/characters.md) | what the player and the enemies share, the three kinds of enemies, adding a new one |
| [Coordinates and units](data/levels/coordinates.md) | where (0, 0) is, which way is down, how vectors and colors are written |
| [Building the map](data/levels/building-the-map.md) | the pieces of `ruins`, how far one can jump, `cargo check-map` |
| [Points](src/level/points.md) | how they are counted |

## Tests

`cargo test -p tinr_game` plays the real game without a window.

| File in `tests/` | |
|------------------|-|
| `demo.rs` | running and jumping in the test room; the data has no mistakes |
| `dash.rs` | the dash: how far, its cooldown, in the air, nothing hurts during it |
| `combat.rs` | attacks, throwing the spear, the red enemy, being safe after a hit |
| `enemies.rs` | the hunter and the thrower |
| `controls.rs` | pause and restart |
| `hearts.rs` | the player's hearts: full, half and empty |
| `constants.rs` | the numbers in the constants file are the ones that are used |
| `ruins.rs` | the big map |
| `map_check.rs` | `cargo check-map` |
