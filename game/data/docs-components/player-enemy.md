[Game](../../README.md) › [Components](components.md)

# Player, Enemy: what it is

```yaml
Player: {}
Enemy: {}
```

Markers with no fields: they only say what the entity is, so game code can find
it. What an entity *does* comes from its other components, which the player and
enemies share: [`Runner`](runner.md) to run and jump, [`Facing`](facing.md) to look left or right,
[`Hand`](hand.md) to hold a weapon. There is no player or enemy "type" with its own movement code:
give an enemy the same components and it moves the same way.
