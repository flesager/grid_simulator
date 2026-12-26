# SPDX-License-Identifier: GPL-3.0-or-later
"""The small pictures laid in the rock: houses, street lamps, hearths. Each is drawn from the `.svg`
beside this file, 5 pixels a cell, on nothing. `python3 art/decor/make.py`, from the root. Needs
Pillow and Chromium."""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

HERE = Path("art/decor")
HOUSES = [f"house-{n}-{state}" for n in range(1, 5) for state in ("dark", "one", "lit")]
VILLAGE = [*HOUSES, "street-dark", "street-lit", "fence"]
FORGE = ["hearth-1", "hearth-2", "hearth-3", "anvil"]


def draw(drawing, picture):
    """Draws an `.svg` as it is, at its own size: what it leaves bare stays bare."""
    browser = shutil.which("chromium") or shutil.which("google-chrome")
    if not browser:
        sys.exit("make.py: Chromium is needed to draw the SVG files")
    text = drawing.read_text()
    size = [round(float(text.split(f'{side}="')[1].split('"')[0])) for side in ("width", "height")]
    # The snap's Chromium only reads and writes in its own folder.
    snap = Path.home() / "snap/chromium/common"
    with tempfile.TemporaryDirectory(dir=snap if snap.is_dir() else None) as tmp:
        # In a page: a window narrower than Chromium's least would crop it.
        page = f'<body style="margin:0;background:transparent">{text}</body>'
        Path(f"{tmp}/a.html").write_text(page)
        command = [browser, "--headless", "--disable-gpu", "--hide-scrollbars", f"--user-data-dir={tmp}/profile"]
        command += ["--default-background-color=00000000", "--force-device-scale-factor=1"]
        command += ["--window-size=800,800", f"--screenshot={tmp}/a.png", f"file://{tmp}/a.html"]
        subprocess.run(command, cwd=tmp, capture_output=True, timeout=90)
        if not Path(f"{tmp}/a.png").exists():
            sys.exit(f"make.py: {drawing} was not drawn")
        drawn = Image.open(f"{tmp}/a.png").convert("RGBA").crop((0, 0, *size))
    plain(drawn).save(picture, optimize=True)


def plain(drawn):
    """The same to the eye, much lighter: a glow is drawn with a grain that weighs, so its alpha goes by
    threes, and the fainter it is, the rounder its colors. On the dark rock, no color moves by more than
    three levels of 256."""
    raw = drawn.tobytes()
    out = bytearray(len(raw))
    for k in range(0, len(raw), 4):
        alpha = raw[k + 3]
        if alpha < 3:
            continue
        if alpha < 250:
            alpha = (alpha + 1) // 3 * 3
        step = max(1, 900 // alpha)
        out[k : k + 4] = *(min(255, (c + step // 2) // step * step) for c in raw[k : k + 3]), alpha
    return Image.frombytes("RGBA", drawn.size, bytes(out))


for name in VILLAGE + FORGE:
    draw(HERE / f"{name}.svg", HERE / f"{name}.png")
