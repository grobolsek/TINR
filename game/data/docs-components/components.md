[Game](../../README.md) › [Data](../../README.md#data)

# Components

What an entity is made of, in the `components:` of a [prefab](../prefabs/prefabs.md) or a
[level](../levels/levels.md). Each page has an example and every field. A field that is
left out keeps its default, unless the table says *required*.

The first three groups, and `PlayerControlled`, `Intent` and `MoveSpeed`, are in the engine
(`engine/src/`); the rest are the game's own (`game/src/`).

## Where it is and how it moves

| Component | |
|-----------|-|
| [`Transform`](transform.md) | where it is, its rotation and scale |
| [`Velocity`](velocity.md) | how it moves |
| [`Spin`](spin.md) | how it turns |
| [`Lifetime`](lifetime.md) | despawned after a while |

## What it looks like

| Component | |
|-----------|-|
| [`Sprite`](sprite.md) | a shape, or a picture from an atlas |
| [`Animator`](animator.md) | which animation is played when |
| [`Parallax`](parallax.md) | far away: the background |
| [`Camera`](camera.md) | what the window shows |

## What it touches

| Component | |
|-----------|-|
| [`Collider`](collider.md) | its shape, and what it touches |
| [`Body`](body.md) | pushed by collisions, and falls |
| [`Grounded`](grounded.md) | knows whether it stands on something |

## Characters

| Component | |
|-----------|-|
| [`PlayerControlled`](intent.md), [`Intent`](intent.md), [`MoveSpeed`](intent.md) | steered by the keys |
| [`Player`](player-enemy.md), [`Enemy`](player-enemy.md) | what it is |
| [`Runner`](runner.md) | runs and jumps, also in the air |
| [`Dash`](dash.md) | a short, fast move with a cooldown |
| [`Facing`](facing.md) | looks left or right |
| [`Health`](health.md) | how much it can take |
| [`Iframes`](iframes.md) | safe for a moment after a hit, and during a dash |
| [`Respawns`](respawns.md) | comes back when it is killed |

## Fighting

| Component | |
|-----------|-|
| [`Hand`](hand.md) | where a character holds things |
| [`Weapon`](weapon.md) | something held in a hand: hitting and throwing |
| [`Thrower`](thrower.md) | an enemy that throws its weapon |

## Enemy AI

| Component | |
|-----------|-|
| [`Brain`](brain.md) | what it sees and what it does |
| [`Pathfinder`](pathfinder.md) | finds the way over the whole level (A*) |

## Other

| Component | |
|-----------|-|
| [`Circle`](circle.md) | the ball of the test room that you can drag |
