[Game](../../README.md) › [Components](components.md)

# Parallax: far away

```yaml
Parallax: {factor: 0.3}
```

| Field    | |
|----------|-|
| `factor` | required: 1 is as near as the game itself, 0.5 is twice as far, so it moves half as fast when the [camera](camera.md) moves; 0 never moves (the sky) |

Only for drawing. Its position is where the camera has to be to see it in the
middle of the window: a tower `at: [6100, 4]` is behind the place at x = 6100.
