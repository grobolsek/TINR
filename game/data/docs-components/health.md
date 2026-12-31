[Game](../../README.md) › [Components](components.md)

# Health: how much it can take

```yaml
Health: {hp: 3, max: 3}
```

| Field | |
|-------|-|
| `hp`  | required: what is left. At 0 or below the entity is despawned, with its children (its weapon). |
| `max` | required: the most it can have |

The player's health is shown top-right: a heart for every hp of `max`, full for those it has
left, and half for a part of one (2.5 is two and a half). The pictures are in the atlas
[`ui`](../atlases/atlases.md#ui-made-from-two-pictures-of-a-heart).

[Weapons](weapon.md) take their `damage` off it, but not in the moment after a hit if it has
[`Iframes`](iframes.md). Every character has Health, from `characters/base`.
