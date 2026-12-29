# Game data

Everything in the game is described by the YAML files in this folder. The Rust
code holds the rules (how the player runs, how a weapon is held); these files
say what exists, where it is, what it looks like and which keys do what.

```
data/
├── input.yaml          which keys trigger which action
├── levels/             what is spawned, and where
├── prefabs/            entity templates
│   ├── camera.yaml     follows the player through a level bigger than the window
│   ├── characters/     base.yaml: what the player and every enemy have
│   ├── enemies/        enemies (red, hunter, thrower)
│   ├── items/          things characters hold (spear, sword)
│   ├── ruins/          the pieces of the big map, with scenery/ and far/ (background)
│   └── world/          walls, floor, platforms
├── atlases/            pictures: one PNG plus a YAML that names its parts
└── animations/         frames, their times, hand positions, hit frames
```

## Checking and hot reload

- `cargo run -p tinr_game -- --check` checks every file and exits:
  `84 files checked, 0 mistakes`. Every mistake is printed as `file:line: what`.
- The game checks everything at startup too, and prints the mistakes in the terminal.
- While the game runs, saving any YAML file here reloads the data and restarts
  the room. If the new data has a mistake, it is printed and the game keeps
  the old data.
- Saving only a PNG does not reload: save its atlas YAML too.

Unknown keys and unknown fields are mistakes, not ignored, so a typo like
`colour:` is reported at its line with the fields that do exist.

## Coordinates

- The window starts at 800×600. In a level without a camera (`room`) the world
  origin (0, 0) is its center: x goes from -400 (left) to 400 (right), y from
  -300 (top) to 300 (bottom). With one (`ruins`) it shows what is around the player.
- With the hitboxes on (`toggle_hitboxes`, 0) the position under the mouse is
  written next to it: that is what goes in `at`.
- **y points down**: positive y is lower on the screen; a jump is negative y.
- Sizes and positions are in pixels; times in seconds; speeds in pixels per second.
- Rotation (`rot`) is in radians, positive turns clockwise on screen.
  `Hand.angle` is the exception: degrees.
- Vectors are written `[x, y]`; colors `[r, g, b]` from 0 to 255.

## Levels: `levels/<name>.yaml`

A list of prefabs to spawn. The game loads `levels/ruins.yaml`; `--level room`
loads `levels/room.yaml` instead (the test room, which the tests use too).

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
| `size`       | no       | `[width, height]`: how big it is. Sets the size of its Sprite and of its Collider, whichever it has, so what you see and what you hit are the same |
| `components` | no       | changes merged over the prefab's components, field by field |

Every entry is checked before anything is spawned: one mistake spawns nothing.
On the same Sprite layer, what is further down in the list is drawn on top.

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
character has is in `characters/base.yaml` (Transform with scale 1, Velocity,
Intent, Facing, Grounded, Body, a 32 × 64 Collider, Runner, Health). Each one
`extends` it and adds only what is its own:

```yaml
# prefabs/enemies/red.yaml
extends: characters/base
name: red
components:
  Enemy: {}
  Runner: {run_speed: 130}   # merged: the rest comes from the base
  Brain: {sight: [350, 180], memory: 1.5, attack_range: 48, wind_up: 0.25, rest: 1.1, jumps: true}
  Facing: {dir: -1}          # starts looking left
  Collider: {layer: Enemy}   # merged: shape and size come from the base
  Hand: {}
  Sprite: {atlas: chars, region: red_idle_0, size: [64, 64], layer: 1}
children:
  - prefab: items/sword
    components: {Collider: {layer: EnemyWeapon, mask: [Player]}}
```

The player adds `Player`, `PlayerControlled` (the keys fill its Intent), the
`Player` collider layer, its hand, its picture and a spear. A new enemy is a new
file in `enemies/` and a line in the level.

There are three, and each thinks in its own way. What makes them different is only
which components they have:

| Prefab | Color | Besides the `Brain` | How it gets at the player |
|--------|-------|---------------------|---------------------------|
| `enemies/red`     | red    | nothing       | straight at it, with a jump where a single one gets it on |
| `enemies/hunter`  | green  | `Pathfinder`  | by the quickest way over the whole level, with as many jumps as it takes (A*) |
| `enemies/thrower` | golden | `Thrower`, `Pathfinder` | throws its sword at where the player is going to be, then has to fetch it |

The other two extend `enemies/red` and change a few numbers and the picture.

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
| `slice`  | none          | `[left, top, right, bottom]`: fill `size` by repeating the picture instead of stretching it (see below) |
| `offset` | `[0, 0]`      | where it is drawn relative to the entity; turns and scales with it, x is mirrored with `flip_x`. The Collider does not move. |
| `angle`  | `0`           | turns only the picture, in degrees, for one that is not drawn pointing right; mirrored with `flip_x` |

`atlas` and `region` go together: with both, the picture is drawn instead of the
shape. A missing atlas or a region it does not have is reported at startup, with
the regions there are. For pixel art, keep `size` a whole multiple of the
region's size (32 → 64, 96).

**Pictures of any size.** With `slice`, the borders of the picture (in its own
pixels) stay at the edges and what is between them repeats:

```yaml
Sprite: {atlas: ruins, region: ground, size: [400, 90], slice: [8, 16, 8, 4]}
```

This ground keeps its 16 pixels of moss on top and 8 of ragged rock at each side,
however wide it is. `[0, 0, 0, 0]` repeats all of it. `size` is then in the
picture's pixels too, so make it bigger with `Transform.scale`.

### Parallax: far away

```yaml
Parallax: {factor: 0.3}
```

| Field    | |
|----------|-|
| `factor` | required: 1 is as near as the game itself, 0.5 is twice as far, so it moves half as fast when the camera moves; 0 never moves (the sky) |

Only for drawing. Its position is where the camera has to be to see it in the
middle of the window: a tower `at: [6100, 4]` is behind the place at x = 6100.

### Camera: what the window shows

```yaml
Camera: {dead_zone: [60, 140], speed: 7, offset: [0, -50], bounds: [0, -1520, 13312, 1440]}
```

| Field       | Default  | |
|-------------|----------|-|
| `dead_zone` | `[0, 0]` | the player can move around in a box this big before the camera moves, so it does not bob with every jump |
| `speed`     | `6`      | how quickly it catches up; higher is quicker |
| `offset`    | `[0, 0]` | it looks at this point, measured from the player |
| `bounds`    | none     | `[left, top, right, bottom]`: the window never shows anything outside |

It follows the `PlayerControlled` entity and starts at it. `prefabs/camera.yaml`
has the settings; the level adds its `bounds`. A level without a camera shows the
world around (0, 0).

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
  air_jumps: 0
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
| `air_jumps`    | how many times it can jump again before it lands: 1 is a double jump (the player), 0 none |

It runs the way `Intent.dir.x` says. Jumping and falling fast are asked for
from outside: for the player by the keys (`Input.jump`, and `fast_fall` held,
only on the `PlayerControlled` entity), for enemies by their `Brain`.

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
Hand: {}
```

With an `Animator`, the animation moves it: every frame says where the hand is
and how the weapon points (see [Animations](#animations-animationsyaml)). Without
one, give `pos` (from the holder's center, for a holder facing right) and `angle`
(degrees; 0 to the right, negative up); both default to 0. They are in the
holder's own units: `Transform.scale` scales them, and what it holds, with it.

The holder also needs a `Facing`, for the way it holds things.

### Weapon: something held in a hand (game)

```yaml
Weapon: {center: [7, 0], damage: 1, throw_speed: 900}
```

| Field    | |
|----------|-|
| `center` | default `[0, 0]`: where the weapon's middle is, measured from the hand, at angle 0 facing right |
| `damage` | default `1`: taken from the `Health` of what it hits |
| `throw_speed` | default `0`, it cannot be thrown: how fast it flies, in pixels per second |

**Attacking.** The `attack` action (left click) plays the holder's `attack`
animation, which moves the hand and the weapon with it. Clicking again during it
does nothing.

**Hitting.** In the animation's `hit_frames`, everything its Collider touches that has a
`Health` loses `damage` hp, once per attack (and the log says
`spear#12 hits red#9: 2 hp left`). It does not matter whether the weapon was
already inside it when the attack began. Something solid and static between the
middles of the holder and the target blocks the hit. Who it can hit is set by the
Collider's `layer` and `mask`: the player's spear is `PlayerWeapon` with mask
`[Enemy]`; an enemy changes its sword to `EnemyWeapon` with mask `[Player]` in its
`children:` entry. A weapon never hits its own holder, and does nothing while
its holder is not attacking.

**Throwing.** The `throw` action (right click) plays the holder's `throw`
animation; in its `release_frame` the weapon leaves the hand and flies at the
mouse (an enemy's: see Thrower). How much it falls on the way is the `gravity_scale`
of its own `Body`. It hurts the first one it can hit and drops there. Off walls and
ceilings it falls down, and it sticks only in the ground, so that it can be reached.
The hand is empty until its thrower goes there (70 px is near enough): no attack, no
throw. Nobody else can pick it up. After 5 seconds in the air (it fell out of the
map), or when it lands in a gap too low for the thrower to get to, it is back in the
hand.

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

### Brain: enemy AI (game)

```yaml
Brain: {sight: [350, 180], memory: 1.5, attack_range: 48, wind_up: 0.25, rest: 1.1, jumps: true}
```

It fills the `Intent` and asks for jumps, as the keys do for the player, so it
needs what a character has. Every field is required.

| Field | |
|-------|-|
| `sight` | how far it sees the player to the sides, and up or down, in pixels. Not through walls |
| `memory` | seconds it keeps after the player when it cannot see it any more: near a ledge, the ledge itself hides who stands on it |
| `attack_range` | it stops and attacks when the player is this near to the side, and not standing higher or lower (a Thrower: when its throw gets there) |
| `wind_up` | seconds it stands still before the attack: the player's time to get away |
| `rest` | seconds from the start of the attack until it does something again: the time to hit back |
| `jumps` | `true`: jumps over gaps and goes up and down steps. `false`: never leaves the ground it stands on. One with a Pathfinder always jumps |

It is always in one mode:

| Mode | What it does | Until |
|------|--------------|-------|
| `Idle` | stands | it sees the player → `Chase` |
| `Chase` | walks towards the player, as far as there is ground | the player is near → `WindUp`; walking does not get it there → `Jump`; it forgets the player → `Idle` |
| `Jump` | flies to the spot it has picked | it lands → `Chase` |
| `WindUp` | stands still for `wind_up` seconds | then it attacks → `Rest` |
| `Rest` | stands still | `rest` seconds are over → `Chase` or `Idle` |
| `Fetch` | only a Thrower: goes to its sword | it has it again → `Chase` or `Idle` |

**Jumping** (without a Pathfinder). At an edge, in front of a step, or when the player stands higher, it
looks down at spots ahead of it from as high as it can jump, and takes the first
one that it can reach, has room to stand on and is not the player's head. If
there is none it stops there, so it does not jump into pits. How high and far it
gets comes from its `Runner`: with `run_speed` 130 and `jump_speed` 700 it is 112
up and, on the same height, over gaps of 75. It goes down as far as it could jump
up again. It does not plan a way with several jumps: it decides again after every
landing.

For one that only stands there, leave the Brain out.

### Pathfinder: finds the way over the whole level (game)

```yaml
Pathfinder: {longest_way: 8}
```

| Field | |
|-------|-|
| `longest_way` | required: a way that takes longer than this many seconds is not worth it; it stays where it is |

The `Brain` says where to go, the Pathfinder how to get there:

1. **The graph.** Once, when the level starts, the level is turned into a graph. Its
   nodes are spots to stand on, up to 40 px apart along everything solid. Its edges
   are moves: walking, dropping off an edge, jumping. Each jump is tried in a small
   simulation with the same steps as the physics, with this character's size and
   `Runner`, and only those that get there are kept. So nothing has to be marked in
   the level, and a slower character gets a graph with fewer jumps.
2. **A\***. When it has somewhere to go, and again every 0.4 s, it looks for the
   quickest way through the graph. A move costs the time it takes. The guess of what
   is still missing is the distance to the side at full speed: never more than it
   really takes, so the way found is the quickest one.
3. **Following it.** It walks to where the jump begins, stops, jumps, and steers in
   the air. If something goes wrong (somebody stood in the way), the next search
   starts from where it is then.

It stops beside the player, not on its head; where there is only room for one, it
waits a step before that. What moves is not in the graph, and a circle counts as the
box around it.

With the hitboxes on, its way is drawn: green where it walks or drops, yellow where it
jumps. A* itself is in the engine (`engine/src/ai/a_star.rs`) and knows nothing about
levels or jumps.

### Thrower: throws its weapon (game)

```yaml
Thrower: {}
```

No fields. Instead of striking, it throws what it holds. That needs a `throw` clip in its
`Animator`, a weapon with a `throw_speed`, and a big `attack_range` in its `Brain`.

It does not aim at where the player is, but at where it is going to be: for every tick
from now on it asks where the player will be then (if it goes on like now; in the air it
falls until it is on the ground) and how fast the throw would have to be to get there at
the same time. The first one that `throw_speed` is enough for is it. So whoever keeps
running gets hit, and whoever turns round does not. It aims a second time when the
weapon leaves the hand, and only throws if nothing solid is in the way.

It is its own sword that flies, not a copy. Until it has fetched it, its hand is empty:
that is the time to get at it. A Pathfinder helps it get there; if it cannot, the sword
is back after 12 seconds. When it is killed, its sword goes too.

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

### Respawns: comes back (game)

```yaml
Respawns: {prefab: enemies/red, at: [50, 100]}
```

| Field | |
|-------|-|
| `prefab` | required: what comes in |
| `at`  | required: where the new one comes in |

On an enemy: when it is killed, a new one comes in at `at`, again and again. An
enemy without it stays dead. In `room` the enemy has it; in `ruins` none do.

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
attack/stab/throw) and the weapons (`spear`, `slash`, `sword`).

### `ruins`: made from tinr-assets

`ruins.png` and `ruins.yaml` are written by a script; run it again after changing
a picture (it needs Python with Pillow):

```
python3 tinr-assets/pack_atlas.py
```

It packs the pictures in `tinr-assets/256px`, at their real size (8 times
smaller), and the ones in `tinr-assets/made`: terrain that can be any size
(`ground`, `rock`, `cave_wall`), and hazy ruins and hills for the background, all
put together from the artist's pictures. The grey `*-base` and `*-accent` files
are left out: they are the same pictures without color. There is also a second
set of character frames (`player_*`, `enemy_*`; the hand's pixel is in a comment).

### `ninjas`: made from the red ninja

`ninjas.png`, `ninjas.yaml` and `animations/ninjas.yaml` are the pictures and clips of
the red ninja in green and gold, with a throw for the golden one. They are written by a
script too (it also needs PyYAML); another color is one more line in it:

```
python3 tinr-assets/recolor_ninjas.py
```

## Building the map: `levels/ruins.yaml`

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

- The highest jump is 130 units: steps of 112 (28 art pixels) are comfortable. The
  widest is about 200; 160 is comfortable.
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

`ok` in every line means there is nothing to do. It takes some ten seconds on
`ruins`, and its exit code is 1 if there is something.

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
| `attack`                                       | the player attacks with what it holds |
| `throw`                                        | the player throws what it holds at the mouse |
| `toggle_hitboxes`                              | shows or hides the colliders; works every frame, even while paused |

Any other action name is allowed: it fires `Input.<name>` on the player when
pressed, for game code to listen to.

## Animations: `animations/*.yaml`

```yaml
atlas: chars                # atlases/chars.yaml
animations:
  blue_stab:
    loop: false             # stays on the last frame; true starts again
    weapon_hand: hand_front # which hand holds the weapon
    hit_frames: [1, 2]      # frames in which an attack hurts
    frames:
    - {x: 0, y: 224, w: 32, h: 32, duration_ms: 110, hand_back: [10, 14], hand_front: [16, 13.5], weapon_angle: -3}
```

Frame 2 of `blue_stab` is the atlas region `blue_stab_2`, and must be at the same
place. Frames count from 0. `release_frame` is the frame in which a throw lets
go. Hands are in pixels of the picture; `weapon_angle` is in degrees, 0 to the
right, negative up. `row`, `weapons` and what is at the top besides `atlas` are
only notes.

### Animator: plays them

```yaml
Animator: {clips: {idle: blue_idle, run: blue_run, jump: blue_jump, attack: blue_stab, throw: blue_throw}}
```

The code says what a character does (the names on the left), the prefab says
what that looks like. It needs a Sprite. `attack` and `throw` play to their end;
otherwise it is `jump` in the air, `run` when it wants to go somewhere, or `idle`.
A character without an `attack` clip cannot attack.

## Running

| Command                                          | |
|--------------------------------------------------|-|
| `cargo run -p tinr_game`                         | play |
| `cargo run -p tinr_game -- --level room`         | play another level: `levels/room.yaml` |
| `cargo run -p tinr_game -- --check`              | check the data files and exit |
| `cargo check-map`                                | check that the map can be played (see Building the map); `cargo check-map --level room` for another level |
| `cargo run -p tinr_game -- --headless --frames 600` | run without a window, print a checksum |
| `cargo run -p tinr_game -- --frames 40 --keys "a@1-30" --screenshot out.png` | hold A for frames 1–30, save frame 40 |
| `--seed 7`                                       | a different random seed |
| `--aim x,y`                                      | put the mouse at that point |

In the game: the `toggle_hitboxes` action (0, the number row) shows or hides the colliders,
and the ways of the enemies that have a Pathfinder.
