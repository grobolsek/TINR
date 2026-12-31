[Game](../../README.md) › [Components](components.md)

# PlayerControlled, Intent, MoveSpeed: steered by the keys

```yaml
PlayerControlled: {}
Intent: {}
MoveSpeed: {speed: 200}     # only for top-down movement
```

- `PlayerControlled`: this is the entity the keys steer. It also receives the
  `Input.<action>` events (`Input.jump`).
- `Intent`: filled in every tick from the [actions](../settings/inputs/input.md) `move_left`, `move_right`,
  `move_up` and `move_down` (`dir`), and the mouse (`aim`). Write `Intent: {}`.
- `MoveSpeed`: sets the Velocity from the Intent, `speed` pixels per second in
  any direction (top-down games); needs a `Velocity`. The platformer player leaves it out: [`Runner`](runner.md)
  moves it instead.
