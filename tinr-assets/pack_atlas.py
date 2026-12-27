#!/usr/bin/env python3
"""Packs the pictures in this folder into one atlas for the game.

    python3 tinr-assets/pack_atlas.py

Writes game/data/atlases/ruins.png and ruins.yaml. Needs Pillow.

- Reads 256px/ (it has every picture; 32px/ has no characters and no layers) and
  shrinks it 8 times. The files are exact 8x enlargements, so nothing is lost.
- Skips *-base.png and *-accent.png: grey copies of the coloured pictures, meant
  for tinting. background-palette.json turns them back into the coloured ones.
- Adds the pictures in made/, at the size they are: terrain and far away ruins put
  together from the artist's pictures. One with the same name (far) replaces it.
"""

import json
import re
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
OUT = HERE.parent / "game" / "data" / "atlases"
NAME = "ruins"
ENLARGED = 8  # how much bigger than the real pixels the 256px files are
WIDTH = 512  # of the atlas; the widest picture is 418

# Parts of a picture that get a name of their own: name -> (picture, x, y, w, h).
# They take no extra room in the atlas.
CROPS = {
    "cliff": ("foreground", 0, 0, 206, 142),
    "gate_ground": ("foreground", 254, 60, 107, 82),
    "stalactites": ("foreground", 243, 0, 121, 45),
    "gate": ("foreground", 280, 62, 36, 42),
    "lamp": ("foreground", 41, 39, 7, 16),
    "lamp_tall": ("foreground", 91, 35, 6, 16),
    "flag": ("foreground", 97, 29, 17, 27),
    "sign": ("foreground", 348, 71, 12, 23),
    "reeds": ("foreground", 134, 80, 38, 18),
}


def region_name(stem):
    """bg-ledge-thin-1 -> ledge_thin_1, bg-layer-sky -> sky, player-idle-1 -> player_idle_0."""
    if not stem.startswith("bg-"):
        # Animation frames count from 0, like the ones in chars.yaml.
        stem = re.sub(r"\d+$", lambda n: str(int(n.group()) - 1), stem)
    return stem.removeprefix("bg-").removeprefix("layer-").replace("-", "_")


def native(path):
    """The picture at its real size; stops if it is not an exact enlargement."""
    big = Image.open(path).convert("RGBA")
    small = big.resize((big.width // ENLARGED, big.height // ENLARGED), Image.Resampling.NEAREST)
    if small.resize(big.size, Image.Resampling.NEAREST).tobytes() != big.tobytes():
        raise SystemExit(f"{path.name} is not an exact {ENLARGED}x enlargement")
    return small


def with_border(im):
    """The picture with its edge pixels repeated once around it, so that drawing
    it enlarged never picks up a neighbour's pixels."""
    w, h = im.size
    out = Image.new("RGBA", (w + 2, h + 2))
    for dx, dy in [(0, 0), (2, 0), (0, 2), (2, 2), (1, 0), (1, 2), (0, 1), (2, 1), (1, 1)]:
        out.paste(im, (dx, dy))
    return out


def place(pictures):
    """Rows from the top, tallest pictures first: ({name: (x, y)}, total height)."""
    at = {}
    x = y = row = 0
    for name, im in sorted(pictures.items(), key=lambda p: (-p[1].height, -p[1].width, p[0])):
        w, h = im.width + 2, im.height + 2
        if x + w > WIDTH:
            x, y, row = 0, y + row, 0
        at[name] = (x + 1, y + 1)  # inside its border
        x, row = x + w, max(row, h)
    return at, y + row


def hands():
    """{region: [x, y]}: where the attack frames hold a weapon, from sprites.json."""
    out = {}
    for animations in json.loads((HERE / "sprites.json").read_text())["characters"].values():
        for frame in (f for frames in animations.values() for f in frames):
            if "hand" in frame:
                out[region_name(Path(frame["file"]).stem)] = frame["hand"]
    return out


def main():
    files = sorted((HERE / "256px").glob("*.png"))
    files = [f for f in files if not f.stem.endswith(("-base", "-accent"))]
    pictures = {region_name(f.stem): native(f) for f in files}
    for f in sorted((HERE / "made").glob("*.png")):
        pictures[f.stem] = Image.open(f).convert("RGBA")
    at, height = place(pictures)

    atlas = Image.new("RGBA", (WIDTH, height))
    for name, (x, y) in at.items():
        atlas.paste(with_border(pictures[name]), (x - 1, y - 1))
    atlas.save(OUT / f"{NAME}.png", optimize=True)

    regions = {name: (*at[name], im.width, im.height) for name, im in pictures.items()}
    for name, (whole, x, y, w, h) in CROPS.items():
        ox, oy, ow, oh = regions[whole]
        assert x + w <= ow and y + h <= oh, f"{name} is outside {whole}"
        regions[name] = (ox + x, oy + y, w, h)

    hand = hands()
    lines = [
        "# Written by tinr-assets/pack_atlas.py: run it again instead of editing this file.",
        "# hand: the pixel inside the 32x32 frame where the weapon is held.",
        f"image: {NAME}.png",
        "regions:",
    ]
    for name, r in sorted(regions.items()):
        note = f"   # hand {hand[name]}" if name in hand else ""
        lines.append(f"  {name + ':':<18} [{', '.join(map(str, r))}]{note}")
    (OUT / f"{NAME}.yaml").write_text("\n".join(lines) + "\n")
    print(f"{len(pictures)} pictures, {len(regions)} regions, {WIDTH}x{height}")


if __name__ == "__main__":
    main()
