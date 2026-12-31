# SPDX-License-Identifier: GPL-3.0-or-later
"""The pictures of the bestiary, one a level: those of `art/monsters`, in 256 colors, less than
half as heavy as there. `python3 art/bestiary/make.py`, from the root."""

import sys
from pathlib import Path

from PIL import Image

sys.path.append("art")
from palette import save_light

BOSSES = [
    "cracked-bell", "carcinos", "weathercock", "bonnacon", "night-train", "ammout", "moth", "filet-fantome", "hydra",
    "aigle-du-ciel", "claw-machine", "sampo", "nian", "grande-oreille", "talos", "bakunawa", "murmuration", "houmbaba",
    "hut-on-hens-legs", "ullikummi", "birdcage", "kelpie", "sea-urchin", "kite-and-reel", "organ", "geyser", "charybdis", "hidebehind", "arachne", "ankou",
    "skoll-and-hati", "rat-king", "naglfar", "aurora-fox", "world-serpent", "magnetic-mountain", "snowman", "heartless-giant",
    "hermit-crab", "snow-queen",
    "ant-lion", "scorpion", "glass-tear", "magic-lantern", "colossi", "dung-beetle", "hourglass", "mirage", "simoom", "glassblower",
    "blasted-oak", "raiju", "telegraph", "ball-lightning", "kraken", "weather-house", "wild-hunt", "leyden-jar", "gates-of-ys", "storm-cloud",
    "shooting-gallery", "dodgems", "phonograph", "shadow-hands", "looking-glass", "love-tester", "knife-thrower", "spirit-photographer", "carousel", "narcissus",
    "fallen-tree", "huldra", "diogenes", "bat", "leshy", "dahu", "star-nosed-mole", "firefly", "log-driver", "boitata",
    "chameleon", "wolf-in-sheeps-clothing", "bowerbird", "strangler-fig", "two-dyers", "teakettle", "hive", "pied-piper", "magpie", "vertumnus",
    "washing-machine", "sphinx", "debris-ring", "candle", "ship-of-theseus", "mosquito", "door", "chord", "other-echo", "silence",
]

for level, boss in enumerate(BOSSES, 1):
    picture = Image.open(Path("art/monsters") / f"boss-{boss}" / "concept.png").convert("RGB")
    save_light(picture, Path("art/bestiary") / f"{level}.png")
