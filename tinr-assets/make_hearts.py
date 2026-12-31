#!/usr/bin/env python3
"""Makes the hearts of the player's health: the shape of one picture in the colors of
another.

    python3 tinr-assets/make_hearts.py

heart_shape.png and heart_colors.png are pixel art that was made bigger, and blurry by
being saved as JPEG. This takes both back to their real pixels, and writes a full, an
empty and a half heart into game/data/atlases/ui.png (ui.yaml says where each one is). Needs Python
with Pillow.
"""

from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
OUT = HERE.parent / "game" / "data" / "atlases" / "ui.png"

NOTHING = (0, 0, 0, 0)
WHITE = (255, 255, 255, 255)
OUTLINE = (30, 28, 29, 255)
BRIGHT = (223, 6, 33, 255)
SHINE = (246, 196, 34, 255)
# All colors of heart_colors.png. The JPEG has thousands: each is the nearest of these.
COLORS = [WHITE, OUTLINE, (85, 15, 23, 255), (154, 13, 30, 255), (195, 7, 31, 255), BRIGHT, SHINE]
# Of heart_shape.png only the outline, the white shine and "something red" matter.
SHAPE_COLORS = [WHITE, OUTLINE, BRIGHT]


def real_pixels(name, size, corner, pixel, colors):
    """The picture in its real `size`: the color in the middle of every big pixel, which
    are `pixel` wide and begin at `corner`. The paper around the heart is see-through."""
    big = Image.open(HERE / name).convert("RGBA")
    # With an edge of paper all around, so that all of the paper is connected.
    small = Image.new("RGBA", (size[0] + 2, size[1] + 2), WHITE)
    for y in range(size[1]):
        for x in range(size[0]):
            middle = (int(corner[0] + (x + 0.5) * pixel), int(corner[1] + (y + 0.5) * pixel))
            seen = big.getpixel(middle)
            near = min(colors, key=lambda c: sum((a - b) ** 2 for a, b in zip(c, seen)))
            small.putpixel((x + 1, y + 1), near)
    ImageDraw.floodfill(small, (0, 0), NOTHING)  # white inside the heart (the shine) stays
    return small.crop((1, 1, size[0] + 1, size[1] + 1))


def inside(heart, y):
    """The stretches of row `y` that are inside the outline, as (first x, how many)."""
    stretches = []
    for x in range(heart.width):
        if heart.getpixel((x, y)) in (NOTHING, OUTLINE):
            continue
        if stretches and sum(stretches[-1]) == x:
            stretches[-1] = (stretches[-1][0], stretches[-1][1] + 1)
        else:
            stretches.append((x, 1))
    return stretches


def colored(shape, colors):
    """`shape` with the shading of `colors`. Both have the same rows, only not as wide: a
    pixel in the middle of a row gets the color from the middle of that row, and so on."""
    heart = shape.copy()
    for y in range(shape.height):
        for (to, n), (start, m) in zip(inside(shape, y), inside(colors, y), strict=True):
            for i in range(n):
                color = colors.getpixel((start + int((i + 0.5) / n * m), y))
                if color == SHINE:
                    color = BRIGHT  # the shine is where the shape has it
                if shape.getpixel((to + i, y)) == WHITE:
                    color = SHINE
                heart.putpixel((to + i, y), color)
    return heart


def empty(full):
    """The same heart without its color: dark grey, only a bit lighter where it was light."""
    heart = full.copy()
    for y in range(heart.height):
        for x, n in inside(full, y):
            for x in range(x, x + n):
                grey = 45 + sum(full.getpixel((x, y))[:3]) // 12
                heart.putpixel((x, y), (grey, grey, grey + 6, 255))
    return heart


def half(full, empty):
    """The left half of the full heart, and the right half of the empty one."""
    heart = empty.copy()
    heart.paste(full.crop((0, 0, full.width // 2, full.height)), (0, 0))
    return heart


def main():
    shape = real_pixels("heart_shape.png", (16, 15), (22, 27.5), 11, SHAPE_COLORS)
    colors = real_pixels("heart_colors.png", (19, 15), (68, -0.5), 17.75, COLORS)
    full = colored(shape, colors)
    hearts = [full, empty(full), half(full, empty(full))]
    step = full.width + 1  # one empty column between
    sheet = Image.new("RGBA", (len(hearts) * step - 1, full.height))
    for i, heart in enumerate(hearts):
        sheet.paste(heart, (i * step, 0))
    sheet.save(OUT)
    print(f"{OUT}: {sheet.width} x {sheet.height}")


if __name__ == "__main__":
    main()
