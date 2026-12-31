[Game](../../README.md) › [Components](components.md)

# Iframes: safe for a moment after a hit, and during a dash

```yaml
Iframes: {time: 0.2}
```

| Field  | |
|--------|-|
| `time` | required: seconds after a hit in which nothing else hurts it |

So several enemies that strike at once hurt only once. It is short on purpose: a
sword attack takes 0.42 s, so the next one of the same enemy hurts again.

A hit in that time does not make it longer, and is used up: the same swing does not
hurt later, and a thrown weapon bounces off.

With a [`Dash`](dash.md) it is also safe for as long as it dashes, whatever `time` is. If
it is still safe from a hit for longer than that, the longer one counts.

Needs [`Health`](health.md) on the same entity. Only the player has it; without it every
hit counts.
