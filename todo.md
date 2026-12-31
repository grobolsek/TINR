# To do

## 1. Fix: the air jump is not given back on landing

Failing tests in `game/tests/demo.rs`: `walking_off_an_edge_leaves_one_jump` and
`walking_off_an_edge_after_a_double_jump_leaves_one_jump`.

`move_runner` (`game/src/characters/runner.rs`) refills `air_jumps_left` only when
jumping off the ground. Whoever walks off a ledge before the first jump, or after a
double jump, has none.

- [x] Refill on every tick it stands on something, before the jump check.
- [x] Remove the `else` that refills now.

## 2. Double jump for the hunter

`air_jumps: 1` on an enemy does nothing by itself: the AI only asks for a jump on the
ground. Only the hunter gets it, so that the three enemies stay different. All of it is
in `game/src/ai/pathfinding/`: `mover.rs`, `way_map.rs` and `follow.rs`.

First with `air_jumps: 0`: nothing changes and all tests still pass. A good commit.

- [x] `Mover` gets `air_jumps` (hunters with an equal `Mover` share a graph).
- [x] `jump: bool` becomes a number of jumps (0, 1, 2) in `Move` and `Step`. Where `ways`
      is built, try the fewest first.

Then the second jump:

- [x] One rule for when it happens, e.g. "in the air and no longer rising". `try_move`
      (imagined) and `follow_ways` (real) must use exactly the same one.
- [x] `highest_jump` counts both jumps.
- [x] `reach`: its `1.2` is about the seconds in the air. A double jump takes about 1.35;
      2.0 worked.
- [x] `follow_ways`: handle "in the air with a jump left" before the "walk to where the
      jump begins" branch, or it steers backwards in the air.
- [x] `Runner: {run_speed: 200, air_jumps: 1}` in `prefabs/enemies/hunter.yaml`.

Tests:

- `every_move_in_the_graph_works_in_the_game` shows whether the two rules are the same.
- `a_hunter_goes_away_from_the_player_if_that_is_the_way` would fail: it now jumps over the
  220 px wall. `air_jumps` is 0 there.

Cost on the ruins map: startup with the graphs went from about 50 to 116 ms (release),
once per level load.

### Maybe: the red one too

It has no graph, so it is more guesswork (`game/src/ai/direct.rs` and `think.rs`).

- [ ] `landing`: the height and the air time of two jumps.
- [ ] The `Mode::Jump` branch in `think` presses the second jump, only if
      `air_jumps_left > 0`. Otherwise the buffered press makes it hop when it lands.

## 3. Attacking turns the player to the mouse

- [x] Turn in `start_attack` (`game/src/combat/attacks/melee.rs`), not in `attack`: enemies use that one
      too, and their `Intent.aim` is never set.
- [x] Only if the attack really began, so that a click during an attack does not turn it.
- [x] `turn_to_intent` (`game/src/characters/facing.rs`) leaves whoever `is_busy` alone. Otherwise a held
      run key turns the player back in the same tick.
- [x] `a_thrown_spear_is_gone_until_it_is_picked_up` (`game/tests/combat.rs`): its mouse is
      still on the left from the throw. Point it at the enemy before the last attack.
- [x] New tests: turns when standing, turns with a run key held, a second click during the
      attack does not turn.

## 4. Menu: play, restart, settings, save

Esc opens it and pauses the game. The engine's `AppState` ("Playing", "Menu") is made for
this and not used yet.

Open and pause:

- [ ] `menu: [escape]` in `settings/inputs/input.yaml`, and a system in
      `game/src/level/controls.rs` that switches the state. It looks at the key itself, as
      `pause` does: there are no `Input.<action>` events while the game is paused.
- [ ] `OnEnter("Menu")` pauses `Time`, `OnExit("Menu")` lets it go on.
- [ ] `pause` and `restart_on_key` only `run_if(in_state("Playing"))`. Otherwise P lets the game
      go on behind the menu.

Show it:

- [ ] `Hud` gets a menu: a title, the lines, which one is selected. The game fills it, the
      platform draws it over a dark background.
- [ ] Up, down and enter choose. The mouse later: only the platform knows how wide a text is.
- [ ] Play: back to "Playing". Restart: `restart(world)`, then the same.
- [ ] When the player is dead it opens by itself, with "You died" as the title and without Play.

Settings page:

- [ ] It changes the `UserSettings`; `apply_settings` in the platform already does the rest.
      `vsync` and `window_size` count from the next start: say so there.
- [ ] Write what is different into `settings/user.yaml`. Nothing writes YAML yet.
- [ ] First: `restart_room` must not start the level again when only files in `settings/` have
      changed. "DataReloaded" only says how many files it were, not which.

## 5. Save progress

Not the whole world, only what is different from the level at its start:

```yaml
level: ruins
points: 4
hp: 2.5
at: [2656, -170]
dead: [31, 40, 52]   # which entries of the level are gone
```

- [ ] `start_room` gives everything it spawns its number: `load_level` returns the entities in
      the order of the file.
- [ ] A handler for "Killed" collects the numbers of the dead. `restart` forgets them.
- [ ] The last place where the player stood (`Grounded`), not where it is now: a save in the
      middle of a fall would kill it after every load.
- [ ] Load: `restart(world)`, take the dead away, then set place, hp and points.
- [ ] The file goes in `game/saves/`, not in git. Not read through `Assets`: every save would
      count as changed data and start the level again.
- [ ] Save and Load in the menu. No Save when the player is dead.
- [ ] Test: save, restart, load, and everything is as it was.

Another line in the level file shifts the numbers: old saves are wrong then.

## 6. Sound

- [ ] Macroquad's `audio` feature in the main `Cargo.toml`.
- [ ] As with the pictures: the engine only has a list of what should be heard, the platform
      loads the files and plays them. Headless and in tests nothing is heard.
- [ ] A folder for the files in `data/`, with a YAML that gives each one a name and a volume.
      `--check` finds names and files that are not there.
- [ ] Music for the level, in a loop; quieter or paused in the menu.
- [ ] `music_volume` and `sound_volume` in the settings.

## 7. Sound effects

Needs 6. They hang on events, so the rules do not have to know about them.

- [ ] There is "Killed", but nothing for a hit: `damage` fires "Hurt" when it really took hp
      (not with `Iframes` left). "Hit" is something else: any two colliders that touch.
- [ ] Hit, killed, the player hurt, the player dead.
- [ ] Jump, second jump, landing, dash.
- [ ] Attack, throw, a weapon that lands, picking it up.
- [ ] The menu: another line, chosen.
- [ ] The same sound a bit higher or lower every time, and not ten at once.

## 8. Effects

Only to look at: they never change the rules. Also on events ("Hurt" from 7, "Killed").

- [ ] On hit: whoever is hurt flashes white, sparks fly (`Lifetime` takes them away again).
- [ ] The player blinks as long as its `Iframes` last. `Sprite` has nothing to hide or fade a
      picture with yet; the flash needs something like it too.
- [ ] On a hit the game stands still for a few hundredths of a second, and the camera shakes.
- [ ] Killed: a puff instead of being gone at once.
- [ ] Dash: a trail of fading pictures, and an animation of its own.
- [ ] Dust when it jumps and lands.

## 9. Abilities to collect

The player starts with a single jump and without a dash, and finds the rest in the level.

- [ ] `player.yaml`: `air_jumps: 0`, no `Dash`.
- [ ] A component for the thing that is picked up. What it gives is in its data, with the
      numbers (`air_jumps`, all of `Dash`), so that they stay out of the code.
- [ ] Prefabs `items/double_jump` and `items/dash`: a sensor that only touches the Player. On
      "Hit" the player gets it, and the thing is gone.
- [ ] Say on screen what it is and which key it needs.
- [ ] Place them in `ruins`: each one before the first spot that needs it. `cargo check-map`
      never jumps twice or dashes, so what is behind such a spot is reported as `NOBODY`.
- [ ] The save (5) has to know which ones the player has.
- [ ] Tests that jump twice or dash have to give the player that first.

More ideas: a wall jump, more hearts, a stronger throw.

## 10. Dash with an attack

A dash that goes through enemies and hurts everyone on its way.

- [ ] Through them: while dashing, the player's `Collider` has only `World` in its `mask` (both
      sides have to list each other to touch), and afterwards what it had before.
- [ ] Then there are no contacts with enemies either. So `move_dash` compares the boxes itself,
      and calls `damage`, once per enemy and dash (as `hurt` does in `Weapon`).
- [ ] `dash_damage` in `Dash`; 0 is a dash as it is now.
- [ ] What if it ends inside an enemy? They would be pushed apart hard. Maybe: through them until
      it is out.
- [ ] Always, or only with an attack during the dash? It could be an ability of its own (9).
- [ ] Tests: it comes out on the other side, everyone on the way is hurt once, walls still stop it.

## 11. Hearts to pick up

Nothing heals the player yet: 3 hearts for the whole map.

- [ ] `heal` in `game/src/combat/health.rs`, next to `damage`: never above `max`.
- [ ] A prefab `items/heart` with the picture from the atlas `ui`, and how much it heals in its
      data. A sensor that only touches the Player, like the abilities (9): the same code can
      pick up both.
- [ ] With full health it stays where it is.
- [ ] A killed enemy sometimes leaves half a heart: a handler for "Killed", as in
      `respawn.rs`. The chance comes from the engine's `Rng`, so that the same seed gives the
      same game.
- [ ] A few in the level too, before hard places.
- [ ] The save (5) has to know which ones of the level are gone.

## 12. Checkpoints

The map is 13312 wide, and dying starts it from the beginning.

- [ ] A prefab with a sensor. Whoever touches it comes in again there; the last one counts. It
      shows that it is on.
- [ ] After dying: back to the checkpoint with full health. The dead enemies stay dead and the
      points stay. That is what loading a save does (5), so make that first: a checkpoint can
      simply save.
- [ ] The menu (4) then needs both: from the checkpoint, and the level from the start.
- [ ] Every 2000 to 3000 pixels, and before hard places. Nowhere an enemy sees it from.

## 13. Keep the WayMaps on a restart

`restart` throws the graphs away and makes them again, although the ground is the same. Since
the crates are optimized that takes about 0.1 s and not 2 s, so it is not urgent.

- [ ] `WayMaps` remembers the boxes that its graphs were made from. After a restart it collects
      them again, and only makes new graphs if they are different.
- [ ] Still a new graph if the numbers of an enemy or the constants change: the `Mover` takes
      care of that already.
- [ ] Test: the same graph after a restart, another one after the ground has changed.

## 14. Minimap

- [ ] As with the `Hud`: the game says what is on it, the platform draws it. Bottom right: the two
      corners at the top are taken.
- [ ] The ground: everything solid that never moves, as boxes. `boxes` in `way_map.rs` collects
      the same. Once per level, not every frame.
- [ ] Only the part around the player. The whole map in 200 pixels would be 67 to 1: a small
      ledge is about one pixel then.
- [ ] The player as a dot, and checkpoints (12). Enemies only if they are near, or not at all:
      otherwise nobody surprises the player.
- [ ] A key (M) shows the whole map, large, and pauses.
- [ ] `show_minimap` in the settings.

Maybe: only what the player has already seen. The save (5) then has to know that too.
