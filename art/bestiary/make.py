# SPDX-License-Identifier: GPL-3.0-or-later
"""The pictures of the bestiary, one a level: those of `art/monsters`, in 128 colors, three
times lighter than there. `python3 art/bestiary/make.py`, from the root."""

from pathlib import Path

from PIL import Image

BOSSES = [
    "cracked-bell", "carcinos", "weathercock", "bonnacon", "night-train", "ammout", "moth", "filet-fantome", "hydra",
    "aigle-du-ciel", "claw-machine", "sampo", "nian", "grande-oreille", "talos", "bakunawa", "murmuration", "houmbaba",
    "hut-on-hens-legs", "ullikummi",
]

for level, boss in enumerate(BOSSES, 1):
    picture = Image.open(Path("art/monsters") / f"boss-{boss}" / "concept.png").convert("RGB")
    light = picture.quantize(128, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.FLOYDSTEINBERG)
    light.save(Path("art/bestiary") / f"{level}.png", optimize=True)
