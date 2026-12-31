[Game](../../README.md) › [Data](../../README.md#data)

# Atlases: `atlases/<name>.yaml`

Many pictures in one PNG, and a YAML that names where each one is.

```yaml
image: atlas.png             # next to this YAML file
regions:
  blue_idle_0: [0, 128, 32, 32]    # x, y, width, height in pixels
  spear:       [0, 288, 32, 32]
```

| Key       | |
|-----------|-|
| `image`   | required: the PNG file, in the same folder as this YAML |
| `regions` | required: name → `[x, y, w, h]`, measured from the image's top-left corner |

Every region must lie inside the image; that is checked at startup. A Sprite
uses a picture with `atlas: <yaml name>` and `region: <region name>`.
`chars.yaml` has the characters' frames (`red_*`, `blue_*`: idle, run, jump,
attack/stab/throw) and the weapons (`spear`, `slash`, `sword`).

## `ruins`: made from tinr-assets

`ruins.png` and `ruins.yaml` are written by a script; run it again after changing
a picture (it needs Python with Pillow):

```
python3 tinr-assets/pack_atlas.py
```

It packs the pictures in `tinr-assets/256px`, at their real size (8 times
smaller), and the ones in `tinr-assets/made`: terrain that can be any size
(`ground`, `rock`, `cave_wall`), and hazy ruins and hills for the background, all
put together from the artist's pictures. The grey `*-base` and `*-accent` files
are left out: they are the same pictures without color. There is also a second
set of character frames (`player_*`, `enemy_*`; the hand's pixel is in a comment).

## `ui`: made from two pictures of a heart

`ui.png` has what is drawn over the game: the hearts of the player's
[health](../docs-components/health.md), full (`heart`), half (`heart_half`) and empty (`heart_empty`). They are
written by a script (it needs Pillow) that gives the shape of `tinr-assets/heart_shape.png`
the colors of `tinr-assets/heart_colors.png`; `ui.yaml` is written by hand:

```
python3 tinr-assets/make_hearts.py
```

## `ninjas`: made from the red ninja

`ninjas.png`, `ninjas.yaml` and `animations/ninjas.yaml` are the pictures and clips of
the red ninja in green and gold, with a throw for the golden one. They are written by a
script too (it also needs PyYAML); another color is one more line in it:

```
python3 tinr-assets/recolor_ninjas.py
```
