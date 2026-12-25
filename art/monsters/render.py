#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Draws the monsters of this folder, and what embodies the player
(art/player), as pictures, and checks their shapes.

    python3 art/monsters/render.py [NAME ...]     (default: all of them)

For each folder NAME with a concept.svg and a shape.txt, writes concept.png
(through Chromium) and shape.png (the cells in the game's colors, 6 pixels a
cell). Then draws sheet.png in each of the two folders, all side by side.
`<g class="echo"/>` in a concept.svg is where Echo goes, whom the player steers:
drawn from art/player/echo/small.svg, facing up, five units for four cells.
Needs Pillow.
"""
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
PLAYER = HERE.parent / "player"
BACKGROUND = (10, 10, 16)
# The characters of a shape: as in the maps drawn as text, plus `o`.
COLORS = {
    "b": (40, 110, 255),
    "g": (40, 200, 70),
    "r": (235, 50, 40),
    "v": (205, 80, 225),
    "#": (228, 228, 234),
    "m": (150, 215, 235),
    "o": (40, 40, 50),
}
CELL = 6
# Largest shapes, in cells: a boss must leave room to fly in its room (300 by
# 240 cells, rock included); an enemy must pass where it is meant to go.
# What the player steers must stay small to slip through every passage.
LARGEST = {"boss": (130, 110), "enemy": (30, 30), "player": (13, 13)}


def read_shape(path):
    """The rows of a shape: lines starting with `;` are comments."""
    rows = [l.rstrip() for l in path.read_text().splitlines() if l.strip() and not l.startswith(";")]
    width = max(map(len, rows))
    return [r.ljust(width, ".") for r in rows]


def check(folder, rows):
    """What is wrong with a shape, as a list of messages."""
    wrong = []
    unknown = {c for r in rows for c in r} - set(COLORS) - {"."}
    if unknown:
        wrong.append(f"unknown characters {sorted(unknown)}")
    kind = "player" if folder.parent == PLAYER else folder.name.split("-")[0]
    size, most = (len(rows[0]), len(rows)), LARGEST[kind]
    if size[0] > most[0] or size[1] > most[1]:
        wrong.append(f"{size[0]}x{size[1]} cells: at most {most[0]}x{most[1]} for a {kind}")
    cells = {(x, y) for y, r in enumerate(rows) for x, c in enumerate(r) if c != "."}
    todo, seen = [next(iter(cells))], set()
    while todo:
        x, y = todo.pop()
        if (x, y) in cells and (x, y) not in seen:
            seen.add((x, y))
            todo += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    if seen != cells:
        wrong.append("in several pieces (allowed if meant: say so in monster.md)")
    return wrong


def draw_shape(rows):
    image = Image.new("RGB", (len(rows[0]) * CELL, len(rows) * CELL), BACKGROUND)
    draw = ImageDraw.Draw(image)
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c in COLORS:
                draw.rectangle((x * CELL, y * CELL, (x + 1) * CELL - 1, (y + 1) * CELL - 1), COLORS[c])
    return image


def with_echo(svg):
    """The text of a drawing, with Echo wherever it asks for it."""
    small = (PLAYER / "echo" / "small.svg").read_text()
    echo = re.search(r'<g id="echo">(.*)</g>\n</svg>', small, re.DOTALL).group(1)
    first, *others = svg.read_text().split('<g class="echo"/>')
    # Each with ids of its own.
    return first + "".join(re.sub(r"\becho-(left|right)\b", rf"echo-{k}-\1", echo) + t for k, t in enumerate(others))


def draw_concept(svg, png, size=(800, 600)):
    browser = shutil.which("chromium") or shutil.which("google-chrome")
    if not browser:
        sys.exit("render.py: Chromium is needed to draw the SVG files")
    # The snap's Chromium only reads and writes in its own folder.
    snap = Path.home() / "snap/chromium/common"
    with tempfile.TemporaryDirectory(dir=snap if snap.is_dir() else None) as tmp:
        Path(f"{tmp}/a.svg").write_text(with_echo(svg))
        command = [browser, "--headless", "--disable-gpu", "--hide-scrollbars", f"--user-data-dir={tmp}/profile"]
        command += [f"--window-size={size[0]},{size[1]}", f"--screenshot={tmp}/a.png", f"file://{tmp}/a.svg"]
        subprocess.run(command, cwd=tmp, capture_output=True, timeout=90)
        if not Path(f"{tmp}/a.png").exists():
            sys.exit(f"render.py: {svg} was not drawn")
        shutil.copy(f"{tmp}/a.png", png)


def sheet(folders, path):
    """Each monster on a row: its concept, then its shape."""
    tiles = []
    for folder in folders:
        concept = Image.open(folder / "concept.png").convert("RGB").resize((400, 300))
        shape = Image.open(folder / "shape.png").convert("RGB")
        # The same scale for all: sizes can be compared.
        shape = shape.resize((shape.width // 2, shape.height // 2), Image.NEAREST)
        tile = Image.new("RGB", (820, 350), BACKGROUND)
        tile.paste(concept, (0, 20))
        tile.paste(shape, (410 + (410 - shape.width) // 2, 20 + (330 - shape.height) // 2))
        ImageDraw.Draw(tile).text((8, 4), folder.name, (228, 228, 234))
        tiles.append(tile)
    columns = 2 if len(tiles) > 3 else 1
    lines = -(-len(tiles) // columns)
    image = Image.new("RGB", (820 * columns, 350 * lines), BACKGROUND)
    for k, tile in enumerate(tiles):
        image.paste(tile, (820 * (k % columns), 350 * (k // columns)))
    image.save(path)


def main():
    for home in (HERE, PLAYER):
        draw_all(home, sys.argv[1:])


def draw_all(home, names):
    found = home.iterdir() if home.is_dir() else []
    folders = sorted(f for f in found if (f / "shape.txt").exists() and (f / "concept.svg").exists())
    for folder in folders:
        if names and folder.name not in names:
            continue
        rows = read_shape(folder / "shape.txt")
        for message in check(folder, rows):
            print(f"{folder.name}: {message}")
        draw_shape(rows).save(folder / "shape.png")
        draw_concept(folder / "concept.svg", folder / "concept.png")
        print(f"{folder.name}: {len(rows[0])}x{len(rows)} cells")
    drawn = [f for f in folders if (f / "concept.png").exists() and (f / "shape.png").exists()]
    if drawn:
        sheet(drawn, home / "sheet.png")


if __name__ == "__main__":
    main()
