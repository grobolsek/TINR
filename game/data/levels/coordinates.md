[Game](../../README.md) › [Data](../../README.md#data) › [Levels](levels.md)

# Coordinates and units

- The window starts at 800×600. In a level without a camera (`room`) the world
  origin (0, 0) is its center: x goes from -400 (left) to 400 (right), y from
  -300 (top) to 300 (bottom). With one (`ruins`) it shows what is around the player.
- With the hitboxes on (`toggle_hitboxes`, 0) the position under the mouse is
  written next to it: that is what goes in `at`.
- **y points down**: positive y is lower on the screen; a jump is negative y.
- Sizes and positions are in pixels; times in seconds; speeds in pixels per second.
- Rotation (`rot`) is in radians, positive turns clockwise on screen.
  `Hand.angle` is the exception: degrees.
- Vectors are written `[x, y]`; colors `[r, g, b]` from 0 to 255.
