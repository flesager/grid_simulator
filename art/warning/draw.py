#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Draws the picture of the seizure warning, pixel by pixel: a player knocked
out, fallen backward from an arcade machine, under the sign they did not read.

    python3 draw.py            writes frames.txt, which the game reads
    python3 draw.py --png DIR  also DIR/frame-N.png and DIR/sheet.png (Pillow)
"""
import math
import sys

W, H, FRAMES = 192, 84, 5
FLOOR = 70

# One letter a color. '.' is empty: the menu's own background.
PALETTE = {
    ".": None,
    "k": (16, 14, 24),     # outlines
    "K": (34, 30, 48),     # dark sides
    "c": (58, 48, 92),     # the machine
    "C": (84, 70, 130),
    "n": (118, 100, 176),  # its edges
    "y": (255, 206, 72),   # its lit sign
    "Y": (255, 238, 160),
    "s": (10, 12, 30),     # its screen
    "w": (240, 240, 248),
    "W": (176, 178, 200),
    "b": (64, 128, 255),   # the four colors of the game
    "g": (52, 210, 96),
    "r": (244, 62, 60),
    "v": (200, 84, 240),
    "1": (24, 40, 84),     # the same, as light in the air
    "2": (18, 60, 38),
    "3": (74, 24, 30),
    "4": (58, 26, 76),
    "h": (92, 56, 34),     # hair
    "H": (128, 82, 48),
    "p": (236, 178, 138),  # skin
    "P": (200, 136, 102),
    "m": (120, 40, 48),    # mouth
    "t": (226, 96, 110),   # tongue
    "d": (150, 216, 244),  # drool
    "D": (208, 242, 255),
    "e": (44, 50, 70),     # thin smoke
    "j": (52, 78, 134),    # jeans
    "J": (36, 56, 100),
    "u": (238, 196, 60),   # shirt
    "U": (196, 150, 36),
    "f": (44, 40, 60),     # floor
    "F": (30, 28, 44),
    "a": (226, 64, 64),    # can
    "x": (220, 220, 228),  # shoes
    "X": (150, 150, 168),
}

FONT = {
    "A": ["###", "#.#", "###", "#.#", "#.#"], "C": ["###", "#..", "#..", "#..", "###"],
    "D": ["##.", "#.#", "#.#", "#.#", "##."], "E": ["###", "#..", "##.", "#..", "###"],
    "G": ["###", "#..", "#.#", "#.#", "###"], "I": ["###", ".#.", ".#.", ".#.", "###"],
    "N": ["##.", "#.#", "#.#", "#.#", "#.#"], "O": ["###", "#.#", "#.#", "#.#", "###"],
    "T": ["###", ".#.", ".#.", ".#.", ".#."], "U": ["#.#", "#.#", "#.#", "#.#", "###"],
    "R": ["##.", "#.#", "##.", "#.#", "#.#"], "H": ["#.#", "#.#", "###", "#.#", "#.#"],
    "F": ["###", "#..", "##.", "#..", "#.."], "!": [".#.", ".#.", ".#.", "...", ".#."],
    "L": ["#..", "#..", "#..", "#..", "###"], "S": ["###", "#..", "###", "..#", "###"],
    "?": ["###", "..#", ".#.", "...", ".#."], "1": [".#.", "##.", ".#.", ".#.", "###"],
    "2": ["###", "..#", "###", "#..", "###"], "3": ["###", "..#", ".##", "..#", "###"],
    "4": ["#.#", "#.#", "###", "..#", "..#"], "5": ["###", "#..", "###", "..#", "###"],
    " ": ["...", "...", "...", "...", "..."],
}


class Grid:
    def __init__(self):
        self.px = [["."] * W for _ in range(H)]

    def put(self, x, y, c):
        x, y = int(x), int(y)
        if 0 <= x < W and 0 <= y < H:
            self.px[y][x] = c

    def rect(self, x0, y0, x1, y1, c):
        for y in range(y0, y1):
            for x in range(x0, x1):
                self.put(x, y, c)

    def poly(self, points, c, edge=None):
        """Filled; with an edge, it must have no hollow."""
        border = set()
        for a, b in zip(points, points[1:] + points[:1]):
            border.update(self.along(a, b))
        ys = [p[1] for p in points]
        for y in range(math.floor(min(ys)), math.ceil(max(ys)) + 1):
            cuts = []
            for (ax, ay), (bx, by) in zip(points, points[1:] + points[:1]):
                if (ay <= y + 0.5) != (by <= y + 0.5):
                    cuts.append(ax + (y + 0.5 - ay) * (bx - ax) / (by - ay))
            cuts.sort()
            # Within its edge, where it has one: no stray pixel outside.
            rim = [x for (x, j) in border if j == y] if edge else []
            for a, b in zip(cuts[::2], cuts[1::2]):
                for x in range(round(a), round(b)):
                    if not edge or rim and min(rim) <= x <= max(rim):
                        self.put(x, y, c)
        if edge:
            for a, b in zip(points, points[1:] + points[:1]):
                self.line(a, b, edge)

    @staticmethod
    def along(a, b):
        n = int(max(abs(b[0] - a[0]), abs(b[1] - a[1]), 1))
        return [(round(a[0] + (b[0] - a[0]) * k / n), round(a[1] + (b[1] - a[1]) * k / n)) for k in range(n + 1)]

    def line(self, a, b, c):
        for x, y in self.along(a, b):
            self.put(x, y, c)

    def ellipse(self, cx, cy, rx, ry, c, edge=None):
        def within(x, y):
            return ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1.0
        for y in range(int(cy - ry) - 1, int(cy + ry) + 2):
            for x in range(int(cx - rx) - 1, int(cx + rx) + 2):
                if within(x, y):
                    rim = not all(within(x + i, y + j) for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1)))
                    self.put(x, y, edge if edge and rim else c)

    def text(self, x, y, words, c):
        for letter in words:
            for j, row in enumerate(FONT[letter]):
                for i, dot in enumerate(row):
                    if dot == "#":
                        self.put(x + i, y + j, c)
            x += 4


def light(g, frame):
    """Beams out of the screen, a color each, that trade places: thick near it,
    thinner and thinner as they go."""
    ox, oy = 50, 26
    for y in range(0, FLOOR):
        for x in range(ox, W):
            far = math.hypot(x - ox, y - oy)
            angle = math.degrees(math.atan2(y - oy, x - ox))
            if not -34 <= angle < 38 or (angle + 34) % 18 < 1.6 or far > 104:
                continue
            k = (int((angle + 34) // 18) + frame) % 4
            # Ordered dots: denser near the screen.
            dots = (x * 2 + y * 3) % 7
            if far < 26 and dots < 4 - far / 9:
                g.put(x, y, "bgrv"[k])
            elif far < 70 or (x + y) % 2 == 0 and far < 88 or (x % 2 == 0 and y % 2 == 0):
                g.put(x, y, "1234"[k])
    # Specks that dance in it.
    for k in range(18):
        x = 56 + (k * 23 + frame * 13) % 70
        y = 4 + (k * 31 + frame * 9) % 52
        if g.px[y][x] in "1234":
            g.put(x, y, "bgrv"[(k + frame) % 4])
            if k % 3 == 0:
                g.put(x + 1, y, "w")


def sign(g, frame):
    """What they did not read, right beside the machine."""
    x, y = 152, 3
    g.rect(x + 16, y + 40, x + 19, FLOOR, "W")
    g.rect(x + 18, y + 40, x + 19, FLOOR, "X")
    g.rect(x + 11, FLOOR - 2, x + 24, FLOOR, "X")
    g.poly([(x, y), (x + 35, y), (x + 35, y + 40), (x, y + 40)], "y", "k")
    g.rect(x + 2, y + 2, x + 34, y + 3, "k")
    g.rect(x + 2, y + 38, x + 34, y + 39, "k")
    g.rect(x + 2, y + 2, x + 3, y + 39, "k")
    g.rect(x + 33, y + 2, x + 34, y + 39, "k")
    # A triangle, and its mark.
    g.poly([(x + 17.5, y + 4), (x + 27, y + 18), (x + 8, y + 18)], "r", "k")
    g.rect(x + 17, y + 8, x + 19, y + 14, "w")
    g.rect(x + 17, y + 15, x + 19, y + 17, "w")
    g.text(x + 10, y + 20, "READ", "k")
    g.text(x + 10, y + 26, "THIS", "k")
    g.text(x + 8, y + 32, "FIRST", "k")


def machine(g, frame):
    # Its side, then its front: all straight.
    g.poly([(8, FLOOR - 3), (8, 11), (18, 5), (18, FLOOR)], "K", "k")
    g.poly([(10, 52), (17, 38), (17, 46), (10, 60)], "v")
    g.poly([(10, 60), (17, 46), (17, 52), (10, 65)], "b")
    g.rect(18, 5, 51, FLOOR, "k")
    g.rect(19, 6, 50, FLOOR, "c")
    # The sign, lit, a wave on it.
    g.rect(17, 3, 52, 14, "k")
    g.rect(18, 4, 51, 13, "y")
    g.rect(18, 4, 51, 5, "Y")
    for k in range(8):
        g.put(20 + 4 * k, 5, "w" if (k + frame) % 2 else "r")
        g.put(20 + 4 * k, 12, "r" if (k + frame) % 2 else "w")
    for i in range(25):
        g.put(22 + i, 8 + round(1.6 * math.sin(i * 0.9 + frame * 1.25)), "k")
    # The screen: what it has to say, and a heart that beats no more.
    g.rect(20, 16, 49, 36, "n")
    g.rect(21, 17, 48, 35, "s")
    g.text(27, 20, "DEAD", "r")
    g.rect(23, 30, 46, 31, "2")
    beat = 23 + 5 * frame
    g.rect(beat, 30, min(beat + 4, 46), 31, "g")
    # The board: its top, its edge, a stick, four buttons.
    g.poly([(18, 38), (51, 38), (56, 45), (13, 45)], "C")
    g.line((18, 38), (13, 45), "k")
    g.line((50, 38), (55, 45), "k")
    g.rect(18, 37, 51, 38, "k")
    g.rect(13, 45, 56, 50, "k")
    g.rect(14, 45, 55, 49, "n")
    g.rect(14, 47, 55, 49, "c")
    g.ellipse(24.5, 42, 3, 1.4, "K")
    g.rect(24, 36, 26, 42, "W")
    g.ellipse(24.5, 34.5, 2.2, 2.2, "r", "k")
    for k, c in enumerate("bgrv"):
        g.rect(33 + 5 * k, 41, 36 + 5 * k, 43, c)
        g.rect(33 + 5 * k, 43, 36 + 5 * k, 44, "k")
    # The door of the coins.
    g.rect(26, 54, 43, 67, "k")
    g.rect(27, 55, 42, 66, "K")
    g.rect(27, 55, 42, 56, "n")
    for x in (31, 37):
        g.rect(x, 58, x + 1, 62, "y" if frame % 2 else "Y")


def player(whole, frame):
    # Drawn feet to the right, then turned over: they fell backward, their feet
    # still by the machine.
    g = Grid()
    breath = [0, 1, 1, 1, 0][frame]
    y = FLOOR - 1
    # Shadow.
    g.rect(70, FLOOR, 154, FLOOR + 1, "F")
    # The legs: one flat, one knee up.
    g.poly([(120, y - 8), (142, y - 6), (142, y), (118, y)], "j", "k")
    g.poly([(116, y - 9), (128, y - 24), (133, y - 21), (125, y - 3), (117, y - 1)], "J", "k")
    g.poly([(128, y - 24), (134, y - 22), (141, y - 4), (134, y - 1)], "j", "k")
    g.poly([(134, y - 4), (142, y - 5), (147, y - 1), (147, y + 1), (134, y + 1)], "x", "k")
    g.line((136, y), (146, y), "r")
    g.poly([(141, y - 13), (147, y - 13), (149, y - 4), (147, y), (141, y)], "x", "k")
    g.line((147, y - 12), (148, y - 3), "r")
    # The belly and the shirt: it breathes.
    # Shoulder first, sloping to the neck.
    g.poly([(91, y - 13), (97, y - 16 - breath), (108, y - 16 - breath), (118, y - 11), (121, y), (91, y), (90, y - 3), (90, y - 10)], "u", "k")
    g.rect(92, y - 3, 119, y, "U")
    # A belt between shirt and jeans, its buckle up.
    g.poly([(116, y - 12), (121, y - 11), (123, y), (118, y)], "h", "k")
    g.rect(118, y - 9, 122, y - 5, "y")
    g.rect(119, y - 8, 121, y - 6, "k")
    for y in range(H):
        for x in range(W):
            if g.px[y][x] != ".":
                whole.put(turned(x), y, g.px[y][x])
    head(whole, frame)
    arm(whole)


def head(g, frame):
    """On its back on the floor, the face to us, so lying on its side for who
    looks: the top of the head to the right."""
    cx, cy = 136, FLOOR - 13
    # Hair on end, as after a socket: away from the face, to the right.
    sway = [0, 1, 0, -1, 0][frame]
    points = [(cx + 1, cy - 12)]
    for k, (i, j) in enumerate([(9, -16), (16, -13), (20, -7), (22, 0), (20, 7), (16, 12), (9, 12)]):
        points += [(cx + i, cy + j + (sway if k % 2 else -sway)), (cx + i * 0.66, cy + j * 0.62 + 1.6)]
    points += [(cx + 2, cy + 12), (cx + 6, cy + 5), (cx + 7, cy), (cx + 6, cy - 5)]
    g.ellipse(cx, cy, 12, 12.4, "p", "k")
    # The neck: from the collar to the jaw, its shade below, no line between.
    g.poly([(120, cy + 1), (125, cy - 2), (127, cy - 2), (127, cy + 9), (120, cy + 9)], "p")
    g.rect(120, cy + 6, 127, cy + 9, "P")
    g.line((120, cy + 1), (125, cy - 2), "k")
    g.line((120, cy + 9), (127, cy + 9), "k")
    # The collar over it, round.
    for k in range(11):
        bulge = round(2.2 * math.sin((k + 0.5) * math.pi / 11))
        g.rect(117 + bulge, cy - 1 + k, 120 + bulge, cy + k, "U")
    g.poly(points, "h")
    for i, j in ((11, -8), (13, -2), (12, 5)):
        g.line((cx + i, cy + j), (cx + i + 4, cy + j), "H")
    # It smokes a little.
    for k in range(3):
        up = (frame * 2 + k * 4) % 10
        x = cx + 13 + 3 * k + round(1.5 * math.sin(up * 0.8 + k))
        g.put(x, cy - 14 - up, "W" if up < 6 else "X")
        g.put(x + 1, cy - 15 - up, "X" if up < 6 else "e")
    # Knocked out: two crosses for eyes, one above the other.
    for ey in (cy - 6, cy + 3):
        g.rect(cx - 3, ey - 1, cx - 2, ey + 2, "P")
        for i in range(-2, 3):
            g.put(cx + 2 + i, ey + i, "k")
            g.put(cx + 2 + i, ey - i, "k")
    # The nose, the mouth wide open, the tongue that hangs out of it, and what
    # runs down the cheek to a pool on the floor.
    g.rect(cx - 4, cy - 3, cx - 2, cy, "P")
    g.ellipse(cx - 7, cy - 1.5, 2.6, 4.4, "m", "k")
    g.rect(cx - 8, cy + 1, cx - 5, cy + 6, "t")
    g.rect(cx - 7, cy + 2, cx - 6, cy + 5, "m")
    for k in range(FLOOR - cy - 6):
        c = "D" if (k + 5 - frame) % 5 == 0 else "d"
        g.put(cx - 8 - (k > 3), cy + 6 + k, c)
        g.put(cx - 7 - (k > 3), cy + 6 + k, "d")
    wide = [10, 11, 11, 12, 12][frame]
    g.rect(cx - 8 - wide // 2, FLOOR, cx - 8 + wide // 2, FLOOR + 1, "d")
    g.rect(cx - 7 - wide // 2, FLOOR + 1, cx - 9 + wide // 2, FLOOR + 2, "d")
    g.rect(cx - 10, FLOOR, cx - 7, FLOOR + 1, "D")
    # Little stars round the head: the game's own colors.
    for k in range(4):
        angle = frame * math.tau / FRAMES + k * math.tau / 4
        sx, sy = cx - 2 + 14 * math.cos(angle), cy - 21 + 3.4 * math.sin(angle)
        for i, j in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)):
            g.put(round(sx) + i, round(sy) + j, "w" if (i, j) == (0, 0) else "bgrv"[k])


def arm(g):
    """The near arm, fallen along the body, palm up, the last coin rolled out of
    it. In proportion: the elbow by the waist, the wrist by the hip, the fingers
    a little farther; the floor seen slantwise shortens what comes to us."""
    # Drawn apart, to be outlined whole: the upper arm goes out from the body, the
    # elbow is its farthest point, the forearm comes back toward the hip.
    limb = Grid()
    y = FLOOR
    limb.poly([(105, y - 5), (111, y - 2), (107, y + 3), (102, y)], "p")
    limb.ellipse(104, y + 1, 2.7, 2.5, "p")
    limb.poly([(103, y - 1), (104, y + 4), (95, y + 5), (95, y + 1)], "p")
    # The hand, half open: palm, fingers that curl.
    limb.ellipse(92.6, y + 2.6, 2.6, 2.2, "p")
    for x, h in ((90, 1), (89, 1), (90, 3), (89, 3), (88, 3), (91, 5), (90, 5), (92, 5)):
        limb.put(x, y + h, "p")
    # Its shade, on the side away from the light.
    for x in range(94, 110):
        rows = [r for r in range(H) if limb.px[r][x] == "p"]
        if rows:
            limb.put(x, max(rows), "P")
    for r in range(1, H - 1):
        for x in range(1, W - 1):
            if limb.px[r][x] != ".":
                g.put(x, r, limb.px[r][x])
            elif any(limb.px[r + n][x + m] != "." for m, n in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                g.put(x, r, "k")
    # The sleeve: round at the shoulder, open half way to the elbow.
    g.poly([(112, FLOOR - 13), (118, FLOOR - 11), (119, FLOOR - 6), (112, FLOOR - 1), (104, FLOOR - 5), (107, FLOOR - 10)], "u")
    g.line((112, FLOOR - 13), (107, FLOOR - 10), "U")
    g.line((107, FLOOR - 10), (104, FLOOR - 6), "U")
    g.line((119, FLOOR - 6), (112, FLOOR - 1), "U")
    g.line((104, FLOOR - 5), (112, FLOOR - 1), "k")
    g.line((105, FLOOR - 6), (113, FLOOR - 2), "U")
    g.ellipse(83, FLOOR + 4, 2, 1, "y")
    g.put(82, FLOOR + 3, "Y")


def turned(x):
    return 210 - x


def floor(g):
    for x in range(W):
        g.put(x, FLOOR, "f")
    for x in range(0, W, 14):
        g.line((x, FLOOR), (x - 8, H - 6), "F")
    g.line((0, FLOOR + 7), (W - 1, FLOOR + 7), "F")


def rubbish(g):
    # A can on its side, what was in it, a slice of pizza.
    y = FLOOR + 5
    g.rect(56, y, 65, y + 5, "a")
    g.rect(56, y, 57, y + 5, "W")
    g.rect(64, y, 65, y + 5, "W")
    g.rect(58, y + 1, 63, y + 2, "w")
    g.rect(46, y + 4, 56, y + 6, "m")
    g.poly([(148, y + 5), (161, y + 1), (163, y + 5)], "y", "U")
    g.put(154, y + 4, "r")
    g.put(158, y + 3, "r")
    g.put(160, y + 5, "g")


def frame(n):
    g = Grid()
    light(g, n)
    floor(g)
    sign(g, n)
    machine(g, n)
    rubbish(g)
    player(g, n)
    return ["".join(row) for row in g.px]


def main():
    frames = [frame(n) for n in range(FRAMES)]
    with open("frames.txt", "w") as out:
        out.write("; The picture of the seizure warning, drawn by draw.py.\n; A letter and its color, then the images, a blank line between two.\n")
        for letter, color in PALETTE.items():
            if color:
                out.write("%s = %d %d %d\n" % (letter, *color))
        for rows in frames:
            out.write("\n" + "\n".join(rows) + "\n")
    if "--png" in sys.argv:
        from PIL import Image
        folder = sys.argv[sys.argv.index("--png") + 1]
        sheet = Image.new("RGB", (W * FRAMES, H), (8, 8, 14))
        for n, rows in enumerate(frames):
            image = Image.new("RGB", (W, H), (8, 8, 14))
            for y, row in enumerate(rows):
                for x, c in enumerate(row):
                    if PALETTE[c]:
                        image.putpixel((x, y), PALETTE[c])
            sheet.paste(image, (n * W, 0))
            image.resize((W * 8, H * 8), Image.NEAREST).save(f"{folder}/frame-{n}.png")
        sheet.save(f"{folder}/sheet.png")


main()
