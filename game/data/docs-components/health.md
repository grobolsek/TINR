[Game](../../README.md) › [Components](components.md)

# Health: how much it can take

```yaml
Health: {hp: 3, max: 3}
```

| Field | |
|-------|-|
| `hp`  | required: what is left. At 0 or below the entity is despawned, with its children (its weapon). |
| `max` | required: the most it can have (for healing and health bars later) |

[Weapons](weapon.md) take their `damage` off it. Every character has it, from
`characters/base`.
