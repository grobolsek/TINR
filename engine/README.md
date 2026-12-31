[tinr](../README.md)

# Engine

Everything that is not this game. It is built on `bevy_ecs`: things are entities, what they
are made of are components, and what happens to them are systems.

It draws nothing and opens no window: that is the [platform](../platform/README.md). So the
whole game also runs in tests, without a window.

## What is in it

| Folder in `src/` | |
|------------------|-|
| `runtime/` | the `App` and its phases, time, the log, app states, and what makes every run the same (a seeded `Rng`, a fixed order of entities) |
| `scene/` | where things are and how they belong together; spawning prefabs and levels |
| `physics/` | gravity and collisions: circles, boxes and planes |
| `graphics/` | what things look like: sprites, atlases, animations, the camera, text on the screen. Only as data |
| `input/` | keys, and the named actions they trigger |
| `events/` | events with names, like `Hit` or `Input.jump`, and who listens to them |
| `data/` | YAML into Rust types, with the file and line of every mistake |
| `assets/` | finding the files, and reading them again when they change |
| `ai/` | A*: the cheapest way through any graph |

## One frame

The game is computed in ticks of the same length, 60 a second, however fast the screen is. A
frame runs 0 to 5 of them; while the game is paused, none.

| Phase | When | What for |
|-------|------|----------|
| `Startup` | once | load the level |
| `First` | every frame | read the input |
| `Decide` | every tick | what does everyone want? The keys, the enemies' AI |
| `Simulate` | every tick | move things |
| `Collide` | every tick | find what touches, and push it apart |
| `Gameplay` | every tick | the rules: damage, timers |
| `SyncPhase` | every tick | work out again what follows from the rest |
| `Update` | every frame | the camera, text on the screen |
| `Render` | every frame | draw (the platform) |
| `Last` | every frame | look for changed files |

## Using it

Everything is added by a `Plugin`: its components, resources, systems and event handlers.
`DefaultPlugins` are the engine's own. A new component takes three steps:

1. a struct with `#[derive(Component, Clone, Deserialize)]`,
2. `app.register_component::<Facing>("Facing")`, so that the data files can name it,
3. a system that does something with it: `app.add_systems(phase::Decide, turn_to_intent)`.

Numbers that belong to the whole game and not to an entity are a resource with a file of its
own: `app.register_settings::<Constants>("constants/constants")` reads it before the level is
loaded, checks it with the other files, and reads it again when it changes. With
`app.register_user_settings::<T>("all", "user")` a second file can change some of them, and does
not have to be there. What every game lets its players set is in
`src/runtime/user_settings.rs`; the platform does what it says.

`use tinr_engine::prelude::*;` brings in what a game needs most.

Tests: `cargo test -p tinr_engine`.
