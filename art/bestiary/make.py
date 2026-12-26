# SPDX-License-Identifier: GPL-3.0-or-later
"""The pictures of the bestiary, one a level: those of `art/monsters`, in 256 colors, less than
half as heavy as there. `python3 art/bestiary/make.py`, from the root."""

from collections import Counter
from pathlib import Path

from PIL import Image

BOSSES = [
    "cracked-bell", "carcinos", "weathercock", "bonnacon", "night-train", "ammout", "moth", "filet-fantome", "hydra",
    "aigle-du-ciel", "claw-machine", "sampo", "nian", "grande-oreille", "talos", "bakunawa", "murmuration", "houmbaba",
    "hut-on-hens-legs", "ullikummi", "birdcage", "kelpie", "sea-urchin", "kite-and-reel", "organ", "geyser", "charybdis", "hidebehind", "arachne", "ankou",
]
# Those of the game, always kept: blue, green, red, violet, and Echo's white.
PURE = bytes.fromhex("286eff 28c846 eb3228 cd50e1 f4f4fa")


def palette(picture):
    """The 256 colors of a picture: the pure ones, and those it needs most. Near colors count as
    one, their mean, which weighs the square root of its pixels: the night, nearly all of a picture,
    would take them all, and leave small things dull."""
    raw = picture.tobytes()
    alike = {}
    for color, count in Counter(zip(raw[::3], raw[1::3], raw[2::3])).items():
        alike.setdefault(tuple(c >> 2 for c in color), []).append((color, count))
    weighed = b""
    for colors in alike.values():
        pixels = sum(count for _, count in colors)
        mean = bytes(round(sum(color[k] * count for color, count in colors) / pixels) for k in range(3))
        weighed += mean * int(pixels**0.5)
    row = Image.frombytes("RGB", (len(weighed) // 3, 1), weighed)
    needed = row.quantize(256 - len(PURE) // 3, method=Image.Quantize.MEDIANCUT, kmeans=2)
    kept = Image.new("P", (1, 1))
    kept.putpalette(PURE + bytes(needed.getpalette()))
    return kept


for level, boss in enumerate(BOSSES, 1):
    picture = Image.open(Path("art/monsters") / f"boss-{boss}" / "concept.png").convert("RGB")
    # Without dithering, the glows would show rings.
    light = picture.quantize(palette=palette(picture), dither=Image.Dither.FLOYDSTEINBERG)
    light.save(Path("art/bestiary") / f"{level}.png", optimize=True)
