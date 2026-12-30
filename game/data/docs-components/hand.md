[Game](../../README.md) › [Components](components.md)

# Hand: where a character holds things

On the holder (the player), not on the weapon: the hand belongs to the
character's picture, and changes with it.

```yaml
Hand: {}
```

With an `Animator`, the animation moves it: every frame says where the hand is
and how the weapon points (see [Animations](../animations/animations.md)). Without
one, give `pos` (from the holder's center, for a holder facing right) and `angle`
(degrees; 0 to the right, negative up); both default to 0. They are in the
holder's own units: `Transform.scale` scales them, and what it holds, with it.

The holder also needs a [`Facing`](facing.md), for the way it holds things.
