[Game](../../README.md) › [Components](components.md)

# Animator: plays the animations

```yaml
Animator: {clips: {idle: blue_idle, run: blue_run, jump: blue_jump, attack: blue_stab, throw: blue_throw}}
```

The clips are in [`animations/*.yaml`](../animations/animations.md). The code says what a character does (the names on the left), the prefab says
what that looks like. It needs a Sprite. `attack` and `throw` play to their end;
otherwise it is `jump` in the air, `run` when it wants to go somewhere, or `idle`.
A character without an `attack` clip cannot attack.
