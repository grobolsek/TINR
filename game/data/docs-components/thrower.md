[Game](../../README.md) › [Components](components.md)

# Thrower: throws its weapon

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
that is the time to get at it. A [Pathfinder](pathfinder.md) helps it get there. When the
sword has been on the ground for 12 seconds
([`give_up_after`](../constants/constants.md#throwing)) it is back in the hand, wherever its thrower
is. When it is killed, its sword goes too.
