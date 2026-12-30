[Game](../../README.md) › [Components](components.md)

# Pathfinder: finds the way over the whole level

```yaml
Pathfinder: {longest_way: 8}
```

| Field | |
|-------|-|
| `longest_way` | required: a way that takes longer than this many seconds is not worth it; it stays where it is |

The [`Brain`](brain.md) says where to go, the Pathfinder how to get there:

1. **The graph.** Once, when the level starts, the level is turned into a graph. Its
   nodes are spots to stand on, up to 40 px apart along everything solid. Its edges
   are moves: walking, dropping off an edge, jumping. Each jump is tried in a small
   simulation with the same steps as the physics, with this character's size and
   `Runner`, and only those that get there are kept. So nothing has to be marked in
   the level, and a slower character gets a graph with fewer jumps. With `air_jumps` in
   its [`Runner`](runner.md) it also tries jumping again in the air, but only where
   fewer jumps are not enough.
2. **A\***. When it has somewhere to go, and again every 0.4 s, it looks for the
   quickest way through the graph. A move costs the time it takes. The guess of what
   is still missing is the distance to the side at full speed: never more than it
   really takes, so the way found is the quickest one.
3. **Following it.** It walks to where the jump begins, stops, jumps, and steers in
   the air. The next jump of the same move comes when it stops rising, in the simulation
   as in the game. If something goes wrong (somebody stood in the way), the next search
   starts from where it is then.

It stops beside the player, not on its head; where there is only room for one, it
waits a step before that. What moves is not in the graph, and a circle counts as the
box around it.

With the hitboxes on, its way is drawn: green where it walks or drops, yellow where it
jumps. A* itself is in the engine (`engine/src/ai/a_star.rs`) and knows nothing about
levels or jumps.
