[Game](../../README.md)

# Points

Not a component: the game counts them. Every enemy (an entity with `Enemy`)
killed by a weapon is 1 point. The points are shown top-left (`Points: 2`), the
log says `+1 point (2)`, and they start again at 0 when the room restarts (the
[`restart`](../../data/settings/inputs/input.md) action, R, or a hot reload).

A kill fires the event `Killed` on what was killed (with `by`: the weapon),
just before it is despawned; the points are one handler of it, so other things
(a sound, a dropped item) can listen to it too.
