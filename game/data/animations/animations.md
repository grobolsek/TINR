[Game](../../README.md) › [Data](../../README.md#data)

# Animations: `animations/*.yaml`

```yaml
atlas: chars                # atlases/chars.yaml
animations:
  blue_stab:
    loop: false             # stays on the last frame; true starts again
    weapon_hand: hand_front # which hand holds the weapon
    hit_frames: [1, 2]      # frames in which an attack hurts
    frames:
    - {x: 0, y: 224, w: 32, h: 32, duration_ms: 110, hand_back: [10, 14], hand_front: [16, 13.5], weapon_angle: -3}
```

Frame 2 of `blue_stab` is the atlas region `blue_stab_2`, and must be at the same
place. Frames count from 0. `release_frame` is the frame in which a throw lets
go. Hands are in pixels of the picture; `weapon_angle` is in degrees, 0 to the
right, negative up. `row`, `weapons` and what is at the top besides `atlas` are
only notes.

An [`Animator`](../docs-components/animator.md) on an entity plays them.
