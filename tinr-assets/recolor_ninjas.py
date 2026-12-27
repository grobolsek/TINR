#!/usr/bin/env python3
"""Makes the other enemies from the red ninja: the same pictures, with another color
instead of red, so that one can tell them apart.

    python3 tinr-assets/recolor_ninjas.py

Writes game/data/atlases/ninjas.png and ninjas.yaml, and game/data/animations/
ninjas.yaml: the clips of the red ninja (from atlas.yaml) for each color, and a throw
for the golden one. Needs Python with Pillow and PyYAML.
"""

import colorsys
from pathlib import Path

import yaml
from PIL import Image

DATA = Path(__file__).resolve().parent.parent / "game" / "data"
# name: hue in degrees, how much more light and how much of the color's strength
COLORS = {"green": (150, 1.15, 0.75), "gold": (42, 1.25, 1.0)}
# The throw: pictures of the attack, in an order that looks like a throw. Which one,
# how long in ms, and where the sword points before it leaves the hand.
THROW = [(1, 110, -150), (3, 60, -60), (2, 110, None), (4, 160, None)]


def recolored(im, hue, light, strength):
    """Every red pixel in the other color, everything else as it is."""
    out = im.copy()
    for y in range(im.height):
        for x in range(im.width):
            r, g, b, a = im.getpixel((x, y))
            h, l, s = colorsys.rgb_to_hls(r / 255, g / 255, b / 255)
            is_red = s > 0.4 and (h < 20 / 360 or h > 335 / 360)
            if a and is_red:
                rgb = colorsys.hls_to_rgb(hue / 360, min(l * light, 0.85), s * strength)
                out.putpixel((x, y), (*(round(v * 255) for v in rgb), a))
    return out


def main():
    source = yaml.safe_load((DATA / "animations" / "atlas.yaml").read_text())
    red = {k.removeprefix("red_"): v for k, v in source["animations"].items() if k.startswith("red_")}
    picture = Image.open(DATA / "atlases" / source["image"]).convert("RGBA")
    size = source["tile_size"]

    rows = []  # (clip name, its settings, its frames with their pictures)
    for color, how in COLORS.items():
        clips = dict(red)
        if color == "gold":
            hit = red["attack"]["frames"]
            frames = [{**hit[i], "duration_ms": ms, "weapon_angle": angle} for i, ms, angle in THROW]
            clips["throw"] = {"loop": False, "frames": frames, "weapon_hand": "hand_front", "release_frame": 1}
        for name, clip in clips.items():
            pictures = []
            for f in clip["frames"]:
                part = picture.crop((f["x"], f["y"], f["x"] + f["w"], f["y"] + f["h"]))
                pictures.append((f, recolored(part, *how)))
            rows.append((f"{color}_{name}", clip, pictures))

    wide = max(len(pictures) for _, _, pictures in rows)
    sheet = Image.new("RGBA", (wide * size, len(rows) * size))
    note = "# Written by tinr-assets/recolor_ninjas.py: run it again instead of editing this file."
    atlas = [note, "image: ninjas.png", "regions:"]
    animations = [note, "atlas: ninjas", "animations:"]
    for row, (name, clip, pictures) in enumerate(rows):
        settings = [f"loop: {str(clip['loop']).lower()}", f"weapon_hand: {clip['weapon_hand']}"]
        settings += [f"{k}: {clip[k]}" for k in ("hit_frames", "release_frame") if k in clip]
        animations += [f"  {name}:", *(f"    {s}" for s in settings), "    frames:"]
        for i, (f, part) in enumerate(pictures):
            x, y = i * size, row * size
            sheet.paste(part, (x, y))
            atlas.append(f"  {name}_{i}: [{x}, {y}, {f['w']}, {f['h']}]")
            angle = f.get("weapon_angle")
            values = f"x: {x}, y: {y}, w: {f['w']}, h: {f['h']}, duration_ms: {f['duration_ms']}, "
            values += f"hand_back: {f['hand_back']}, hand_front: {f['hand_front']}"
            values += f", weapon_angle: {angle}" if angle is not None else ""
            animations.append(f"      - {{{values}}}")
    sheet.save(DATA / "atlases" / "ninjas.png", optimize=True)
    (DATA / "atlases" / "ninjas.yaml").write_text("\n".join(atlas) + "\n")
    (DATA / "animations" / "ninjas.yaml").write_text("\n".join(animations) + "\n")
    print(f"{len(rows)} clips, {sheet.width}x{sheet.height}")


if __name__ == "__main__":
    main()
