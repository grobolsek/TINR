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

- [ ] `Mover` gets `air_jumps` (hunters with an equal `Mover` share a graph).
- [ ] `jump: bool` becomes a number of jumps (0, 1, 2) in `Move` and `Step`. Where `ways`
      is built, try the fewest first.

Then the second jump:

- [ ] One rule for when it happens, e.g. "in the air and no longer rising". `try_move`
      (imagined) and `follow_ways` (real) must use exactly the same one.
- [ ] `highest_jump` counts both jumps.
- [ ] `reach`: its `1.2` is about the seconds in the air. A double jump takes about 1.35;
      2.0 worked.
- [ ] `follow_ways`: handle "in the air with a jump left" before the "walk to where the
      jump begins" branch, or it steers backwards in the air.
- [ ] `Runner: {run_speed: 200, air_jumps: 1}` in `prefabs/enemies/hunter.yaml`.

Tests:

- `every_move_in_the_graph_works_in_the_game` shows whether the two rules are the same.
- `a_hunter_goes_away_from_the_player_if_that_is_the_way` will fail: it now jumps over the
  220 px wall. Make the wall higher, or set `air_jumps` to 0 there.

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
