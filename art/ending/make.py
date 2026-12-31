# SPDX-License-Identifier: GPL-3.0-or-later
"""The six pictures of the ending, one a page: drawn from the `.svg` beside this file, 800
by 600, in 256 colors. `python3 art/ending/make.py`, from the root. Needs Pillow and Chromium."""

import sys
import tempfile
from pathlib import Path

from PIL import Image

sys.path += ["art", "art/monsters"]
from palette import save_light
from render import draw_concept

HERE = Path("art/ending")

with tempfile.TemporaryDirectory() as tmp:
    for page in range(1, 7):
        drawn = Path(tmp) / f"{page}.png"
        draw_concept(HERE / f"{page}.svg", drawn)
        save_light(Image.open(drawn).convert("RGB"), HERE / f"{page}.png")
