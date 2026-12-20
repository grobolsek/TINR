# Game data

Everything in the game is described by the YAML files in this folder. The Rust
code holds the rules (how the player runs, how a weapon is held); these files
say what exists, where it is, what it looks like and which keys do what.

```
data/
├── input.yaml          which keys trigger which action
├── levels/             what is spawned, and where
├── prefabs/            entity templates
│   ├── characters/     base.yaml: what the player and every enemy have
│   ├── enemies/        enemies (red)
│   ├── items/          things characters hold (spear)
│   └── world/          walls, floor, platforms
├── atlases/            pictures: one PNG plus a YAML that names its parts
└── animations/         notes for later: frames, hand positions (not read yet)
```

## Checking and hot reload

- `cargo run -p tinr_game -- --check` checks every file and exits:
  `13 files checked, 0 mistakes`. Every mistake is printed as `file:line: what`.
- The game checks everything at startup too, and prints the mistakes in the terminal.
- While the game runs, saving any YAML file here reloads the data and restarts
  the room. If the new data has a mistake, it is printed and the game keeps
  the old data.
- Saving only a PNG does not reload: save its atlas YAML too.

Unknown keys and unknown fields are mistakes, not ignored, so a typo like
`colour:` is reported at its line with the fields that do exist.

## Coordinates

- The window is 800×600. The world origin (0, 0) is the center of the window:
  x goes from -400 (left) to 400 (right), y from -300 (top) to 300 (bottom).
- **y points down**: positive y is lower on the screen; a jump is negative y.
- Sizes and positions are in pixels; times in seconds; speeds in pixels per second.
- Rotation (`rot`) is in radians, positive turns clockwise on screen.
  `Hand.angle` is the exception: degrees.
- Vectors are written `[x, y]`; colors `[r, g, b]` from 0 to 255.

## Levels: `levels/<name>.yaml`

A list of prefabs to spawn. The game loads `levels/room.yaml`.

```yaml
spawns:
  - {prefab: player, at: [-250, 100]}
  - {prefab: world/box, at: [150, 200]}
  # change components for this one spawn only:
  - {prefab: world/platform, at: [0, 0], components: {Sprite: {color: [200, 0, 0]}}}
```

| Key          | Required | What it does |
|--------------|----------|--------------|
| `prefab`     | yes      | the prefab's path under `prefabs/`, without `.yaml` |
| `at`         | no       | where to spawn it; sets `Transform.pos` |
| `components` | no       | changes merged over the prefab's components, field by field |

Every entry is checked before anything is spawned: one mistake spawns nothing.

## Prefabs: `prefabs/<path>.yaml`

A template for an entity. `prefabs/world/box.yaml` is named `world/box`.

```yaml
extends: world/solid        # start from another prefab
name: box                   # shown in the log; default: the file name
components:                 # merged over what the parent has, field by field
  Collider: {shape: rect, size: [80, 120], layer: World}
  Sprite: {shape: rect, size: [80, 120], color: [150, 105, 60]}
remove: [Velocity]          # drop a component the parent has
children:                   # prefabs spawned with this one
  - prefab: items/spear
    components: {Sprite: {layer: 0}}   # optional changes for this child
    relations: [OwnedBy]               # optional; default [ChildOf]
```

| Key          | What it does |
|--------------|--------------|
| `extends`    | another prefab to start from. Its components and children are kept; this file's components are merged over them. Prefabs that extend each other in a circle are a mistake. |
| `name`       | the entity's name, for the log. Default: the parent's name, or the file name. |
| `components` | the components, by name (see below). With `extends`, only the fields written here change. |
| `remove`     | names of components from the parent to leave out. |
| `children`   | other prefabs spawned together with this one, each with `prefab`, and optional `components` and `relations`. |

**Children** are `ChildOf` the new entity by default: they move, turn and scale
with it, and are despawned with it. Their `Transform` is relative to the parent.
`relations` can name other relationships instead (see Relations).

## Characters: `prefabs/characters/base.yaml`

The player and the enemies are the same kind of thing: a character. What every
character has is in `characters/base.yaml` (Transform with scale 2, Velocity,
Intent, Facing, Grounded, Body, a 32 × 64 Collider, Runner, Health). Each one
`extends` it and adds only what is its own:

```yaml
# prefabs/enemies/red.yaml
extends: characters/base
name: red
components:
  Enemy: {}
  Facing: {dir: -1}          # starts looking left
  Collider: {layer: Enemy}   # merged: shape and size come from the base
  Hand: {pos: [9, 0], angle: 0}
  Sprite: {atlas: chars, region: red_idle_0, size: [64, 64], layer: 1}
children:
  - prefab: items/spear
    components: {Collider: {layer: EnemyWeapon, mask: [Player]}}
```

The player adds `Player`, `PlayerControlled` (the keys fill its Intent), the
`Player` collider layer, its hand, its picture and a spear. A new enemy is a new
file in `enemies/` and a line in the level. Enemies have no AI yet: nothing
fills their Intent, so they stand still.

## Components

What each component does and its fields. A field that is left out keeps its
default, unless the table says *required*.

### Transform: where it is

```yaml
Transform: {pos: [0, 20], rot: 0, scale: 1}
```

| Field   | Default  | |
|---------|----------|-|
| `pos`   | `[0, 0]` | position; relative to the parent for a child |
| `rot`   | `0`      | rotation in radians, positive is clockwise |
| `scale` | `1`      | size; scales the Sprite and the Collider |

Every entity that is drawn or collides needs one. `Transform: {}` is enough.

### Velocity: how it moves

```yaml
Velocity: {v: [100, 0]}
```

| Field | Default  | |
|-------|----------|-|
| `v`   | `[0, 0]` | pixels per second. Bodies with a Velocity also fall (Gravity). |

### Spin: how it turns

```yaml
Spin: {speed: 3.14}
```

| Field   | Default | |
|---------|---------|-|
| `speed` | `0`     | radians per second |

### Sprite: what it looks like

A shape (rectangle or circle) or a picture from an atlas.

```yaml
Sprite: {shape: rect, size: [80, 120], color: [150, 105, 60]}
Sprite: {shape: circle, radius: 36, color: [250, 200, 70]}
Sprite: {atlas: chars, region: blue_idle_0, size: [64, 64], layer: 1, offset: [0, -6]}
```

| Field    | Default       | |
|----------|---------------|-|
| `shape`  | `rect`        | `rect` or `circle`; not used for a picture |
| `size`   | `[32, 32]`    | width and height of a rect, and of a picture on screen |
| `radius` | `16`          | radius of a circle |
| `color`  | `[255, 0, 0]` | fill color of the shape; not used for a picture |
| `layer`  | `0`           | higher layers are drawn on top |
| `atlas`  | none          | the atlas the picture is in (`chars` is `atlases/chars.yaml`) |
| `region` | none          | the picture's name in that atlas |
| `flip_x` | `false`       | draw it mirrored left to right |
| `offset` | `[0, 0]`      | where it is drawn relative to the entity; turns and scales with it, x is mirrored with `flip_x`. The Collider does not move. |

`atlas` and `region` go together: with both, the picture is drawn instead of the
shape. A missing atlas or a region it does not have is reported at startup, with
the regions there are. For pixel art, keep `size` a whole multiple of the
region's size (32 → 64, 96).

### Collider: what it touches

```yaml
Collider: {shape: rect, size: [32, 64], layer: Player}
Collider: {shape: circle, radius: 36, layer: World}
Collider: {shape: plane, normal: [0, -1], layer: World}
Collider: {shape: rect, size: [20, 10], layer: PlayerWeapon, mask: [Enemy], sensor: true}
```

| Field    | Default   | |
|----------|-----------|-|
| `shape`  | required  | `rect`, `circle` or `plane` |
| `size`   | -         | required for `rect`: width and height, above 0 |
| `radius` | -         | required for `circle`, above 0 |
| `normal` | -         | required for `plane`: the direction out of the solid side. A floor is `[0, -1]`, a left wall `[1, 0]`. A plane is an endless wall through the entity's position. |
| `layer`  | `Default` | what it is: any name you choose (`Player`, `World`, `Enemy`...) |
| `mask`   | `[*]`     | the layers it touches; `*` is all. Two colliders touch only if each one's mask has the other's layer. |
| `sensor` | `false`   | a sensor reports contacts but never pushes or is pushed (pickups, weapon hitboxes) |

The shape is centered on the entity and turns and scales with it. The `toggle_hitboxes` action (0) in the game
shows the colliders: green with a Body, cyan without, yellow for sensors.
Touching fires the events `Hit` and `HitEnd` on both entities.

### Body: pushed by collisions

```yaml
Body: {}                                  # moves, mass 1
Body: {static: true}                      # never moves (walls, floor)
Body: {mass: 3, gravity_scale: 0.4, restitution: 0.6}
```

| Field           | Default | |
|-----------------|---------|-|
| `static`        | `false` | never moves, as if its mass were endless |
| `mass`          | `1`     | the heavier body is pushed less |
| `restitution`   | `0`     | bounce: 0 slides along, 1 bounces fully. Of two bodies, the bouncier one decides. |
| `gravity_scale` | `1`     | how strongly it falls: 0 floats, 2 falls twice as fast. Only with a Velocity. |

Without a Body, a Collider only reports contacts. Children are never pushed:
they move with their parent.

### Grounded: knows whether it stands on something

```yaml
Grounded: {}
```

No fields: the physics fills it in every tick. The player needs it to jump.

### Lifetime: despawned after a while

```yaml
Lifetime: {remaining: 1.5}
```

| Field       | Default  | |
|-------------|----------|-|
| `remaining` | required | seconds until the entity (and its children) is despawned |

### PlayerControlled, Intent, MoveSpeed: steered by the keys

```yaml
PlayerControlled: {}
Intent: {}
MoveSpeed: {speed: 200}     # only for top-down movement
```

- `PlayerControlled`: this is the entity the keys steer. It also receives the
  `Input.<action>` events (`Input.jump`).
- `Intent`: filled in every tick from the actions `move_left`, `move_right`,
  `move_up` and `move_down` (`dir`), and the mouse (`aim`). Write `Intent: {}`.
- `MoveSpeed`: sets the Velocity from the Intent, `speed` pixels per second in
  any direction (top-down games); needs a `Velocity`. The platformer player leaves it out: `Runner`
  moves it instead.

### Player, Enemy: what it is (game)

```yaml
Player: {}
Enemy: {}
```

Markers with no fields: they only say what the entity is, so game code can find
it. What an entity *does* comes from its other components, which the player and
enemies share: `Runner` to run and jump, `Facing` to look left or right, `Hand`
to hold a weapon. There is no player or enemy "type" with its own movement code:
give an enemy the same components and it moves the same way.

### Runner: runs and jumps, following its Intent (game)

```yaml
Runner:
  run_speed: 260
  ground_accel: 2400
  air_accel: 1400
  jump_speed: 700
  jump_buffer: 0.1
  fast_fall: 2400
```

Every field is required.

| Field          | |
|----------------|-|
| `run_speed`    | top running speed, pixels per second |
| `ground_accel` | how fast that speed is reached (and lost) on the ground |
| `air_accel`    | the same in the air |
| `jump_speed`   | upward speed when a jump starts. The highest jump is about jump_speed² / (2 · 1800) px. |
| `jump_buffer`  | seconds: a jump asked for this long before landing still happens |
| `fast_fall`    | extra pull down while falling fast in the air |

It runs the way `Intent.dir.x` says. Jumping and falling fast are asked for
from outside: for the player by the keys (`Input.jump`, and `fast_fall` held,
only on the `PlayerControlled` entity), later for enemies by their AI.

Needs `Transform`, `Velocity`, `Intent`, `Grounded`, `Collider` and `Body` on
the same entity.

### Facing: looks left or right (game)

```yaml
Facing: {}           # starts looking right
Facing: {dir: -1}    # starts looking left
```

| Field | Default | |
|-------|---------|-|
| `dir` | `0`     | below 0 looks left; 0 and above looks right |

With an `Intent`, it turns to the way the Intent last moved (no input keeps the
last direction). Its `Sprite` gets `flip_x` when looking left, and what it holds
in its `Hand` is mirrored.

### Hand: where a character holds things (game)

On the holder (the player), not on the weapon: the hand belongs to the
character's picture, and changes with it.

```yaml
Hand: {pos: [10, -1], angle: -10}
```

| Field   | |
|---------|-|
| `pos`   | required: where the hand is, relative to the holder's center, for a holder facing right |
| `angle` | required: degrees; 0 points what it holds to the right, negative turns it up |

To work out `pos` from the atlas: take the hand's pixel in the character's 32px
tile (`hand_front` in `animations/atlas.yaml`), subtract the tile's center
`[16, 16]` and multiply by the drawing scale (64 / 32 = 2).
`[21, 15.5]` → `([21, 15.5] - [16, 16]) × 2` ≈ `[10, -1]`. `angle` is that
frame's `weapon_angle`. Both are in the holder's own units: a holder with
`Transform.scale` 2 scales them, and what it holds, with it.

The holder also needs a `Facing`, for the way it holds things.

### Weapon: something held in a hand (game)

```yaml
Weapon: {center: [7, 0], damage: 1, reach: 20, thrust_time: 0.25}
```

| Field    | |
|----------|-|
| `center` | default `[0, 0]`: where the weapon's middle is, measured from the hand, at angle 0 facing right |
| `damage` | default `1`: taken from the `Health` of what it hits, while thrusting |
| `reach`  | default `0`: how far a thrust pushes it out along its own direction, in the holder's pixels. 0: it does not thrust |
| `thrust_time` | default `0.25`: seconds for a thrust, out and back |

**Thrusting.** The `attack` action (left click) thrusts every weapon the player
holds: it slides `reach` out along the way it points and back, smoothly, in
`thrust_time`. Clicking again during a thrust does nothing.

**Hitting.** When a *thrusting* weapon's Collider *starts* touching something
with a `Health`, that thing loses `damage` hp (and the log says
`spear#12 hits red#9: 2 hp left`). Who it can hit is set by the Collider's
`layer` and `mask`: the player's spear is `PlayerWeapon` with mask `[Enemy]`; an
enemy changes its spear to `EnemyWeapon` with mask `[Player]` in its
`children:` entry. A weapon never hits its own holder, and does nothing while
it is not thrusting. A spear that already touches the enemy when the thrust
starts does not count (no new contact): step back first.

The weapon must be a child of an entity with a `Hand` (in the holder's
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

### Health: how much it can take (game)

```yaml
Health: {hp: 3, max: 3}
```

| Field | |
|-------|-|
| `hp`  | required: what is left. At 0 or below the entity is despawned, with its children (its weapon). |
| `max` | required: the most it can have (for healing and health bars later) |

Weapons take their `damage` off it. Every character has it, from
`characters/base`.

### Points (game)

Not a component: the game counts them. Every enemy (an entity with `Enemy`)
killed by a weapon is 1 point. The points are shown top-left (`Points: 2`), the
log says `+1 point (2)`, and they start again at 0 when the room restarts (hot
reload).

A kill fires the event `Killed` on what was killed (with `by`: the weapon),
just before it is despawned; the points are one handler of it, so other things
(a sound, a dropped item) can listen to it too.

### Circle: the ball you drag (game)

```yaml
Circle: {}
```

No fields. While the `drag` action is held on it, it follows the mouse.

## Relations

Children use these names in `relations:`.

| Name         | When the target is despawned | |
|--------------|-------------------------------|-|
| `ChildOf`    | despawned too                 | the default: moves with the target, Transform relative to it |
| `OwnedBy`    | despawned too                 | belongs to it (an inventory item), but does not move with it |
| `Instigator` | kept, only the link goes      | who caused it (who threw a spear) |

## Atlases: `atlases/<name>.yaml`

Many pictures in one PNG, and a YAML that names where each one is.

```yaml
image: atlas.png             # next to this YAML file
regions:
  blue_idle_0: [0, 128, 32, 32]    # x, y, width, height in pixels
  spear:       [0, 288, 32, 32]
```

| Key       | |
|-----------|-|
| `image`   | required: the PNG file, in the same folder as this YAML |
| `regions` | required: name → `[x, y, w, h]`, measured from the image's top-left corner |

Every region must lie inside the image; that is checked at startup. A Sprite
uses a picture with `atlas: <yaml name>` and `region: <region name>`.
`chars.yaml` has the characters' frames (`red_*`, `blue_*`: idle, run, jump,
attack/stab/throw) and the weapons (`spear`, `slash`, `spear_thrown`).

## Input: `input.yaml`

```yaml
bindings:
  move_left:  [a, left]
  jump:       [w, up, space]
```

Each action lists the keys that trigger it. Key names are lowercase: `a`–`z`, `key0`–`key9` (the number row),
`space`, `left`, `right`, `up`, `down`, `f1`–`f12`, `mouse_left`, `mouse_right`.

Actions the code reads:

| Action                                         | Used by |
|------------------------------------------------|---------|
| `move_left`, `move_right`, `move_up`, `move_down` | the player's Intent |
| `jump`                                         | `Input.jump` event: the player jumps |
| `fast_fall`                                    | the player's `Runner` falls faster while held in the air |
| `drag`                                         | drags the Circle |
| `attack`                                       | thrusts the player's weapons |
| `toggle_hitboxes`                              | shows or hides the colliders; works every frame, even while paused |

Any other action name is allowed: it fires `Input.<name>` on the player when
pressed, for game code to listen to.

## Not read yet

`animations/atlas.yaml` describes the animations (frames, durations, hand
positions, weapon angles, hit frames). Nothing reads it yet: it is the source
for `chars.yaml`'s regions and for the `Hand` numbers, and will be used when
animation is added.

## Running

| Command                                          | |
|--------------------------------------------------|-|
| `cargo run -p tinr_game`                         | play |
| `cargo run -p tinr_game -- --check`              | check the data and exit |
| `cargo run -p tinr_game -- --headless --frames 600` | run without a window, print a checksum |
| `cargo run -p tinr_game -- --frames 40 --keys "a@1-30" --screenshot out.png` | hold A for frames 1–30, save frame 40 |
| `--seed 7`                                       | a different random seed |
| `--aim x,y`                                      | put the mouse at that point |

In the game: the `toggle_hitboxes` action (0, the number row) shows or hides the colliders.
