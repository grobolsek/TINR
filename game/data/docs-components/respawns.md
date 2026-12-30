[Game](../../README.md) › [Components](components.md)

# Respawns: comes back

```yaml
Respawns: {prefab: enemies/red, at: [50, 100]}
```

| Field | |
|-------|-|
| `prefab` | required: what comes in |
| `at`  | required: where the new one comes in |

On an enemy: when it is killed, a new one comes in at `at`, again and again. An
enemy without it stays dead. In `room` the enemy has it; in `ruins` none do.
