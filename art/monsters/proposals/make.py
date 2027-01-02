#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Draws the sheets of this folder, of enemies to choose from: each one large, then at its real size in two
small scenes, what it does and how one beats it.

    python3 art/monsters/proposals/make.py [WORD ...]     (default: all; else the sheets whose name has it)

The shapes are read from ../enemy-NAME/shape.txt. echo.png is art/player/echo/small.svg. Needs Pillow.
"""
import math, sys
from pathlib import Path
from PIL import Image, ImageChops, ImageDraw, ImageFont
HERE = Path(__file__).resolve().parent
M = HERE.parent
sys.path.insert(0, str(M)); import render as R
OUT = HERE
Z = 4            # pixels a cell, as on a screen 1920 wide
K = 2            # drawn so much larger, then reduced
W, H = 112, 62   # a scene, in cells
P = Z * K
VIVID = {"b": (0, 92, 255), "g": (0, 255, 44), "r": (255, 24, 8), "v": (196, 64, 250)}
LONG = {"b": 15, "g": 36, "r": 66}
C = dict(R.COLORS)
ROCK, EDGE, LINE, DIM = (30, 31, 43), (120, 122, 142), (244, 244, 250), (140, 142, 160)
font = lambda s, b=False: ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf" % ("-Bold" if b else ""), s)
ECHO = Image.open(HERE / "echo.png").convert("RGBA")

def smooth(a, b, v):
    t = min(1, max(0, (v - a) / (b - a))); return t * t * (3 - 2 * t)

def sprite(name, flip=False, rot=0, recolor=None, z=P, dim=1.0, only=None):
    rows = R.read_shape(M / f"enemy-{name.split(':')[0]}" / f"shape{name.split(':')[1] if ':' in name else ''}.txt")
    if name == "kama-itachi": recolor = {**(recolor or {}), "o": "#"}  # the game draws its eye white
    if only: rows = ["".join(c if c in only else "." for c in r) for r in rows]
    if recolor: rows = ["".join(recolor.get(c, c) for c in r) for r in rows]
    if flip: rows = [r[::-1] for r in rows]
    for _ in range(rot // 90): rows = ["".join(r[x] for r in rows[::-1]) for x in range(len(rows[0]))]
    w, h = len(rows[0]), len(rows)
    im = Image.new("RGBA", (w * z + 2 * z, h * z + 2 * z)); d = ImageDraw.Draw(im)
    at = lambda x, y: rows[y][x] if 0 <= x < w and 0 <= y < h else "."
    for y in range(h):
        for x in range(w):
            c = at(x, y)
            if c == ".": continue
            X, Y = (x + 1) * z, (y + 1) * z
            col = tuple(int(v * dim) for v in C[c])
            d.rectangle((X, Y, X + z - 1, Y + z - 1), fill=col)
    # As the game does: a dark line along the edge, inside.
    t = max(1, z // 4) - 1
    for y in range(h):
        for x in range(w):
            if at(x, y) == ".": continue
            X, Y = (x + 1) * z, (y + 1) * z
            for (dx, dy, box) in ((0, -1, (X, Y, X + z - 1, Y + t)), (0, 1, (X, Y + z - 1 - t, X + z - 1, Y + z - 1)),
                                  (-1, 0, (X, Y, X + t, Y + z - 1)), (1, 0, (X + z - 1 - t, Y, X + z - 1, Y + z - 1))):
                if at(x + dx, y + dy) == ".": d.rectangle(box, fill=(20, 20, 28))
    if name == "hushling":  # the thin gray strokes of a hush, lying flat
        for k, y in enumerate(range(2, h - 1, 2)):
            xs = [x for x in range(w) if at(x, y) == "o"]
            if xs: d.line(((min(xs) + 2.2 + k % 2) * z, (y + 1.5) * z, (max(xs) + .2 + k % 2) * z, (y + 1.5) * z), fill=(120, 120, 132), width=max(1, z // 3))
    return im

class Scene:
    def __init__(s):
        s.im = Image.new("RGB", (W * P, H * P), R.BACKGROUND); s.d = ImageDraw.Draw(s.im); s.solid = Image.new("L", (W * Z, H * Z), 255)
    def box(s, x0, y0, x1, y1, fill, edge=None, r=0):
        s.d.rounded_rectangle((x0 * P, y0 * P, x1 * P, y1 * P), r * P, fill=fill, outline=edge, width=P // 3 if edge else 0)
    def rock(s, *b):
        s.box(*b, ROCK, EDGE); ImageDraw.Draw(s.solid).rectangle([v * Z for v in b], fill=0)
    def water(s, *b):
        s.box(*b, (14, 30, 52), (60, 90, 130))
        for k in range(int((b[3] - b[1]) // 7)):
            y = b[1] + 4 + 7 * k
            for x in range(int(b[0]) + 3 + 4 * (k % 2), int(b[2]) - 6, 14): s.d.line([((x + i) * P, (y + .7 * math.sin(i * 1.2)) * P) for i in range(6)], fill=(44, 72, 110), width=K * 2)
    def ice(s, *b):
        s.box(*b, (92, 128, 150), (190, 220, 235))
        for x in range(int(b[0]) + 2, int(b[2]) - 5, 12): s.d.line((x * P, (b[3] - 2) * P, (x + 4) * P, (b[3] - 7) * P), fill=(170, 205, 222), width=K)
    def sand(s, *b, glass=False):
        if glass:
            s.box(*b, (26, 42, 50), (170, 215, 225)); s.d.line(((b[0] + 1.5) * P, (b[3] - 2) * P, (b[2] - 2) * P, (b[1] + 2) * P), fill=(150, 200, 210), width=K * 2)
        else:
            s.box(*b, (112, 102, 82), (170, 156, 126)); ImageDraw.Draw(s.solid).rectangle([v * Z for v in b], fill=0)
            for k in range(int((b[2] - b[0]) * (b[3] - b[1]) / 9)):
                x, y = b[0] + 1 + (k * 7.3) % (b[2] - b[0] - 2), b[1] + 1 + (k * 4.1) % (b[3] - b[1] - 2); s.d.point((x * P, y * P), fill=(70, 62, 50)); s.d.rectangle((x * P, y * P, x * P + 4, y * P + 2), fill=(76, 68, 54))
    def wet(s, *b):
        s.box(*b, (20, 40, 62), (80, 130, 170), 3)
        for y in range(int(b[1]) + 4, int(b[3]) - 2, 6): s.d.line([((b[0] + 3 + i) * P, (y + .6 * math.sin(i)) * P) for i in range(int(b[2] - b[0]) - 6)], fill=(50, 88, 120), width=K)
    def leaves(s, x0, y0, x1, y1, c):
        col = C[c]; dark = tuple(v // 2 for v in col); s.box(x0, y0, x1, y1, tuple(v // 4 for v in col), dark, 2)
        k = 0; y = y0 + 1.5
        while y < y1 - 1:
            x = x0 + 1.5 + (k % 2) * 1.5
            while x < x1 - 1: s.d.ellipse(((x - .9) * P, (y - .6) * P, (x + .9) * P, (y + .6) * P), fill=tuple(int(v * .7) for v in col)); x += 3
            y += 2; k += 1
    def light(s, x, y, r, c):
        o = Image.new("RGB", s.im.size); d = ImageDraw.Draw(o)
        for k in range(3): q = r * (1 - .25 * k); d.ellipse(((x - q) * P, (y - q) * P, (x + q) * P, (y + q) * P), fill=tuple(int(v * (.13 + .07 * k)) for v in c))
        s.im = ImageChops.lighter(s.im, o); s.d = ImageDraw.Draw(s.im); s.ring(x, y, r, tuple(int(v * .6) for v in c))
    def wave(s, x, y, way, c, near, far, half=None, wl=None, hush=None):
        """Fronts going `way` (degrees, 0 to the right) from there, between these distances."""
        col, wl = VIVID[c], wl or LONG[c]; half = half or {"b": 20, "g": 36, "r": 55}[c]
        line = []
        for k in range(int(far + 2) * 4):
            r = k / 4; ph = (-1.33 + math.tau * (far - r) / wl + 1.33) % math.tau - 1.33
            on = smooth(near - 2, near + 4, r) * (1 - smooth(far - .5, far, r)) * (1 - .35 * (r - near) / max(1, far - near))
            e = smooth(-1.33, -1.22, ph); wh = e * (1 - smooth(-.95, -.55, ph)) * smooth(.3, .6, on)
            tl = e * (1 - smooth(-.3, 1.9, ph)) * on
            line.append((wh, tl))
        o = Image.new("RGB", (W * Z, H * Z)); px = o.load(); a0 = math.radians(way)
        for j in range(H * Z):
            dy = (j + .5) / Z - y
            for i in range(W * Z):
                dx = (i + .5) / Z - x; r = math.hypot(dx, dy)
                if r >= far or r < near - 2: continue
                a = abs((math.atan2(dy, dx) - a0 + math.pi) % math.tau - math.pi) / math.radians(half)
                if a > 1.5: continue
                wh, tl = line[int(r * 4)]; g = 1 - smooth(.55, 1.5, a)
                wh *= smooth(.35, .75, g); tl *= g
                px[i, j] = tuple(int(min(255, v * tl * (1 - wh) + 255 * wh)) for v in col)
        o = Image.composite(o, Image.new("RGB", o.size), s.solid)
        o = o.resize(s.im.size, Image.BICUBIC); r, g, b = o.split()  # over the ground, not mixed with it
        bare = ImageChops.invert(ImageChops.lighter(ImageChops.lighter(r, g), b))
        s.im = ImageChops.add(ImageChops.multiply(s.im, Image.merge("RGB", (bare,) * 3)), o); s.d = ImageDraw.Draw(s.im)
    def put(s, name, x, y, **k):
        alpha = k.pop("alpha", 1.0); im = sprite(name, **k)
        if alpha < 1: im.putalpha(im.getchannel("A").point(lambda v: int(v * alpha)))
        s.im.paste(im, (int(round(x)) * P - (im.width // P) // 2 * P, int(round(y)) * P - (im.height // P) // 2 * P), im)
    def ship(s, x, y, way=0):
        n = round(16 * .8 * P); e = ECHO.resize((n, n), Image.LANCZOS).rotate(-way - 90, Image.BICUBIC)
        s.im.paste(e, (int(x * P - n / 2), int(y * P - n / 2)), e)
    def arrow(s, pts, c=LINE, dash=False, w=.7, head=True):
        pts = curve(pts)
        for k in range(len(pts) - 1):
            if not dash or k % 4 < 2: s.d.line([(p[0] * P, p[1] * P) for p in pts[k:k + 2]], fill=c, width=int(w * P))
        if head:
            (x1, y1), (x0, y0) = pts[-1], pts[-4]; a = math.atan2(y1 - y0, x1 - x0)
            s.d.polygon([((x1 + 2.4 * math.cos(a + t)) * P, (y1 + 2.4 * math.sin(a + t)) * P) for t in (0, 2.4, -2.4)], fill=c)
    def ring(s, x, y, r, c=LINE, w=.5, dash=False):
        b = ((x - r) * P, (y - r) * P, (x + r) * P, (y + r) * P)
        for a in (range(0, 360, 20) if dash else [0]): s.d.arc(b, a, a + (11 if dash else 360), fill=c, width=int(w * P))
    def cross(s, x, y, r=3, c=LINE):
        for q in (1, -1): s.d.line(((x - r) * P, (y - q * r) * P, (x + r) * P, (y + q * r) * P), fill=c, width=int(.8 * P))
    def bits(s, x, y, c, n=9, r=8):
        for k in range(n):
            a = k * 2.4; q = r * (.5 + .5 * ((k * 7) % 5) / 4); t = .6 + .3 * (k % 3); X, Y = x + q * math.cos(a), y + q * math.sin(a)
            s.d.rectangle(((X - t) * P, (Y - t) * P, (X + t) * P, (Y + t) * P), fill=C[c])
    def bolt(s, pts):
        for c, w in ((VIVID["b"], 1.2), (LINE, .5)): s.d.line([(x * P, y * P) for x, y in pts], fill=c, width=int(w * P), joint="curve")
    def say(s, x, y, t, c=LINE):
        half = s.d.textlength(t, font(13 * K, True)) / 2 / P; x = min(max(x, half + 1), W - half - 1)
        s.d.text((x * P, y * P), t, c, font(13 * K, True), anchor="mm", stroke_width=K * 2, stroke_fill=(10, 10, 16))
    def done(s): return s.im.resize((W * Z, H * Z), Image.LANCZOS)

def curve(p):
    if len(p) == 2: p = [p[0], ((p[0][0] + p[1][0]) / 2, (p[0][1] + p[1][1]) / 2), p[1]]
    out = []
    for i in range(len(p) - 1):
        a, b, c, d = p[max(0, i - 1)], p[i], p[i + 1], p[min(len(p) - 1, i + 2)]
        n = max(4, int(math.dist(b, c) / 1.2))
        for k in range(n):
            t = k / n; out.append(tuple(.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3) for j in (0, 1)))
    return out + [p[-1]]

WIDE, TOP, TALL = 1240, 58, 350
def card(im, y, title, where, colors, line, big, scenes, caps):
    d = ImageDraw.Draw(im); d.line((16, y, WIDE - 16, y), fill=(52, 54, 72), width=2)
    d.text((20, y + 9), title, LINE, font(22, True)); x = 32 + d.textlength(title, font(22, True))
    for c in colors: d.rounded_rectangle((x, y + 13, x + 20, y + 33), 4, fill=C[c]); x += 26
    d.text((x + 6, y + 13), where, DIM, font(15)); d.text((20, y + 40), line, (214, 216, 228), font(16)); assert d.textlength(line, font(16)) < WIDE - 36, line
    rows = big.pop("rows", None); n = max(sprite(big["name"], z=4).size) // 4 - 2
    z = 2 * (232 // n // 2); s = sprite(big["name"], z=z, **{k: v for k, v in big.items() if k != "name"})
    if rows: rows(im, y)
    else: im.paste(s, (20 + (272 - s.width) // 2, y + 70 + (248 - s.height) // 2), s)
    for k, (sc, cap) in enumerate(zip(scenes, caps)):
        X = 306 + k * (W * Z + 14); pic = Scene(); sc(pic); im.paste(pic.done(), (X, y + 70)); d.rectangle((X - 1, y + 69, X + W * Z, y + 70 + H * Z), outline=(52, 54, 72))
        d.text((X + 2, y + 72 + H * Z + 3), cap, (190, 193, 210), font(14)); assert d.textlength(cap, font(14)) < W * Z + 4, cap
def sheet(file, title, cards):
    im = Image.new("RGB", (WIDE, TOP + TALL * len(cards) + 8), R.BACKGROUND); d = ImageDraw.Draw(im)
    d.text((20, 14), title, LINE, font(23, True)); d.text((WIDE - 20, 22), "scenes: real size, on a screen 1920 wide", DIM, font(13), anchor="ra")
    for k, c in enumerate(cards): card(im, TOP + k * TALL, *c)
    im.save(OUT / file, optimize=True); print(file, im.size)

RED, GRN, BLU = ({"b": c} for c in "rgb")

SHEETS = []

# ---- 1-10
def mouse1(s):
    s.wave(14, 31, 0, "b", 6, 44); s.ship(14, 31); s.put("lid-mouse", 62, 31); s.arrow([(55, 24), (44, 14), (30, 12)], DIM); s.arrow([(84, 31), (70, 31)], DIM, True, head=False); s.say(44, 7, "sent back")
def mouse2(s):
    s.ship(46, 10, 62); s.wave(46, 10, 62, "b", 5, 34); s.put("lid-mouse", 62, 38); s.arrow([(16, 34), (24, 14), (38, 9)], dash=True); s.arrow([(54, 46), (48, 54), (56, 58), (66, 54)], DIM); s.say(88, 50, "turns slowly")
def wisp1(s):
    s.ship(30, 31, 0); s.arrow([(38, 31), (52, 31)]); s.put("will-o-wisp", 72, 31); s.arrow([(80, 31), (102, 31)], C["g"]); s.d.ellipse([v * P for v in (53, 17, 59, 23)], fill=C["g"]); s.arrow([(66, 26), (60, 22)], C["g"], head=False); s.say(56, 11, "spits"); s.say(91, 24, "backs off")
def wisp2(s):
    s.rock(0, 0, 112, 10); s.rock(96, 10, 112, 62); s.wave(38, 42, -27, "g", 6, 62); s.ship(38, 42, -27); s.put("will-o-wisp", 86, 18); s.say(70, 54, "drive it into a corner")
# ---- 11-20
COLD = {"r": "#", "#": "o"}
def pig1(s):
    s.wave(8, 31, 0, "r", 6, 74, 32); s.ship(10, 31); s.put("pig-iron", 94, 15, recolor=COLD); s.say(96, 26, "cold: slow, hard"); s.put("pig-iron", 52, 38); s.arrow([(45, 38), (24, 34)], C["r"]); s.say(50, 50, "hot: it charges")
def pig2(s):
    s.ship(12, 31); s.put("pig-iron", 42, 31, recolor=COLD); s.ring(42, 31, 9, DIM, dash=True); s.say(42, 47, "blue while hot:"); s.say(42, 53, "a block, for good")
    s.put("weasel-leap", 72, 22, recolor=RED); s.put("weasel-leap", 82, 42, recolor=RED); s.arrow([(65, 23), (54, 15), (40, 13), (26, 18)], DIM, True); s.say(90, 9, "others go round")
def chain(s, a, b, sag, c=(228, 228, 234)):
    pts = curve([a, ((a[0] + b[0]) / 2 + sag, (a[1] + b[1]) / 2), b]); far = 0
    for p, q in zip(pts, pts[1:]):
        far += math.dist(p, q)
        if far > 2.6: far = 0; s.ring(*q, 1.1, c, .55)
def dogs1(s):
    chain(s, (54, 11), (54, 51), 12); s.put("firedogs", 50, 11); s.put("firedogs", 50, 51, recolor={"r": "b"}); s.ship(26, 31); s.arrow([(43, 10), (16, 9)], C["r"]); s.arrow([(43, 52), (16, 53)], C["b"]); s.arrow([(56, 31), (40, 31)], DIM); s.say(76, 31, "the chain shoves")
def dogs2(s):
    s.wave(14, 20, -4, "r", 6, 36, 40); s.ship(14, 20, -4); s.bits(52, 12, "r"); chain(s, (64, 46), (88, 22), 6, DIM); s.put("firedogs", 58, 46, recolor={"r": "b"}); s.arrow([(51, 45), (28, 27)], C["b"]); s.say(78, 54, "the other, faster")
SHEETS.append(("lands-01-20.png", "The village without light, the forge under the mountain", [
    ("The Lid Mouse", "1-10, the village", "b", "It comes behind a pan lid that sends waves back. It turns slowly: be quicker than its lid.", {"name": "lid-mouse"}, (mouse1, mouse2), ("From the front, the lid reflects.", "Run round it, or use a mirror: blue from the side or behind.")),
    ("The Will-o'-the-Wisp", "1-10, the village", "g", "It keeps its distance: come near and it backs off, go away and it follows. It spits from afar.", {"name": "will-o-wisp"}, (wisp1, wisp2), ("It never rams. Its sparks break in flight, to green.", "Corner it, or turn your back: it comes after you, into range.")),
    ("The Pig of Iron", "11-20, the forge", "r", "Cold, it is armor and walks. Red heats it: it can be hurt, and it charges. Blue while it glows: cast iron, for good.", {"name": "pig-iron"}, (pig1, pig2), ("Keep red on it, and it breaks; let go, and it cools.", "Or make a wall of it, where you want one. It counts as beaten.")),
    ("The Firedogs", "11-20, the forge", "rb", "Two dogs, one chain: they run on both sides of you, and the chain between them sweeps you along.", {"name": "firedogs"}, (dogs1, dogs2), ("The dogs wound, the chain only shoves.", "Break one: the chain drops, and the last one runs at you.")),
]))
# ---- 21-30
LAMP = (235, 50, 40)
def fish1(s):
    s.light(64, 31, 26, LAMP); s.ship(14, 31); s.put("lantern-fish", 70, 33); s.put("weasel-leap", 52, 14, recolor=GRN); s.put("weasel-leap", 54, 50, recolor=GRN); s.arrow([(61, 33), (40, 32)], DIM, True); s.say(98, 10, "its light"); s.arrow([(94, 13), (86, 19)], DIM, head=False)
def fish2(s):
    s.light(70, 31, 26, LAMP); s.wave(14, 31, 0, "b", 6, 50, 17); s.wave(14, 31, 0, "g", 46, 78, 15, wl=15); s.ship(14, 31); s.put("lantern-fish", 76, 31); s.say(30, 50, "blue..."); s.say(72, 50, "...is green in there")
def puff1(s):
    s.wave(12, 31, 0, "r", 6, 62, 30); s.ship(12, 31); s.put("puffer:-full", 72, 31); s.put("puffer", 100, 12); s.say(100, 21, "small"); s.say(72, 48, "red or green: it fills")
def puff2(s):
    for r in (14, 20, 26): s.ring(66, 31, r, (170, 176, 196), .8)
    s.put("puffer", 66, 31); s.ship(18, 31); s.arrow([(38, 31), (27, 31)], DIM); s.put("weasel-leap", 100, 18, flip=True, recolor=RED); s.arrow([(86, 24), (93, 21)], DIM); s.put("weasel-leap", 98, 48, flip=True, recolor=RED); s.arrow([(86, 41), (91, 44)], DIM)
# ---- 31-40
def ox1(s):
    s.wave(8, 31, 0, "r", 8, 42, 40); s.ship(8, 31)
    s.put("musk-ox", 58, 31); s.put("musk-ox", 84, 31, flip=True); s.put("musk-ox", 71, 16, rot=90); s.put("musk-ox", 71, 46, rot=270); s.say(28, 54, "brows outward")
def ox2(s):
    s.put("musk-ox", 84, 31, flip=True); s.put("musk-ox", 71, 16, rot=90); s.put("musk-ox", 71, 46, rot=270); s.ring(58, 31, 6, DIM, dash=True)
    s.put("musk-ox", 24, 31); s.arrow([(50, 31), (34, 31)], DIM, head=False); s.wave(34, 54, -38, "r", 7, 34, 34); s.ship(34, 54, -50); s.say(20, 20, "one charges"); s.say(97, 8, "a gap")
def nar1(s):
    s.water(0, 8, 112, 54); s.ice(40, 8, 64, 54); s.ship(52, 16, 90); s.box(40, 28, 64, 38, (14, 30, 52), (60, 90, 130)); s.put("narwhal", 48, 33); s.arrow([(39, 33), (14, 33)]); s.arrow([(104, 33), (57, 33)], DIM, True, head=False); s.say(86, 24, "it cuts the bridge")
def nar2(s):
    s.water(0, 8, 112, 54); s.ice(50, 22, 82, 42); s.wave(14, 32, 0, "g", 8, 46, 30); s.put("narwhal", 66, 32); s.ship(14, 32); s.say(66, 48, "frozen in: stuck")
SHEETS.append(("lands-21-40.png", "The drowned shore, the Far North", [
    ("The Lantern Fish", "21-30, the shore", "g", "It carries a red light: in it, waves change color, yours too. What breaks its pack is no longer what it was.", {"name": "lantern-fish"}, (fish1, fish2), ("It stays behind its pack, and lights it.", "In a red light, blue breaks green: one narrow shot is enough.")),
    ("The Puffer", "21-30, the shore", "b", "Blue breaks it. Any other color fills it: round as a buoy, nothing hurts it, then it bursts and shoves everyone.", {"name": "puffer"}, (puff1, puff2), ("The wrong color is not lost: it is swallowed.", "Use it: fill it in the middle of a pack, and all are thrown back.")),
    ("The Musk Oxen", "31-40, the Far North", "r", "Three or four stand in a ring, brows outward: nothing gets in. One at a time leaves the ring, and charges.", {"name": "musk-ox"}, (ox1, ox2), ("The ring never breaks by itself.", "Dodge the one that charges: its flank is bare, and so is the gap.")),
    ("The Narwhal", "31-40, the Far North", "g", "It swims faster than you fly, only in water, and saws through the ice you made.", {"name": "narwhal"}, (nar1, nar2), ("Under ice one sees it come. No bridge lasts.", "Blue on the water round it: it is caught in ice. Then green.")),
]))
# ---- 41-50
def jer1(s):
    s.ship(12, 34); s.wave(12, 34, 0, "b", 6, 46, 20); s.sand(54, 22, 62, 46); s.sand(78, 10, 86, 30); s.put("jerboa", 74, 38); s.arrow([(98, 14), (92, 22), (88, 34), (80, 38)], DIM, True); s.say(58, 53, "heaps it kicked up")
def jer2(s):
    s.sand(54, 22, 62, 46, glass=True); s.wave(12, 34, 0, "b", 6, 74, 18); s.ship(12, 34); s.put("jerboa", 74, 34); s.say(58, 53, "red made it a window"); 
def bee1(s):
    s.wave(12, 20, 12, "b", 6, 48, 15); s.ship(12, 20, 12); s.put("mirror-beetle", 62, 31); s.arrow([(54, 34), (46, 48), (36, 58)], C["m"]); s.say(20, 54, "sent off aslant"); s.say(86, 31, "shut: a mirror")
def bee2(s):
    s.wave(12, 31, 0, "b", 6, 62, 18); s.ship(12, 31); s.put("mirror-beetle:-open", 66, 31, flip=False); s.arrow([(94, 31), (80, 31)], DIM, True, head=False); s.say(92, 50, "it flies: bare")
# ---- 51-60
def worm1(s):
    s.wet(34, 14, 104, 52); s.ship(12, 31); s.wave(12, 31, 0, "r", 6, 42, 30); s.put("rainworm:-half", 54, 20); s.put("rainworm:-half", 56, 43); s.arrow([(68, 30), (62, 22)], DIM); s.arrow([(68, 34), (64, 42)], DIM); s.put("rainworm", 88, 32); s.say(88, 46, "whole"); s.say(50, 32, "cut")
def worm2(s):
    s.box(34, 14, 104, 52, (26, 25, 26), (70, 66, 62), 3)
    for k in range(9): x, y = 40 + (k * 23) % 58, 18 + (k * 11) % 30; s.arrow([(x, y), (x + 3, y + 2), (x + 7, y + 1)], (62, 58, 54), head=False, w=.4)
    s.ship(12, 31); s.wave(12, 31, 0, "r", 6, 52, 34); s.put("rainworm", 62, 32); s.put("rainworm:-half", 90, 24); s.say(70, 58, "dry ground: it can hardly crawl")
def her1(s):
    s.wave(10, 31, 0, "g", 8, 60, 30); s.put("umbrella-heron:-open", 76, 31); s.put("weasel-leap", 102, 31, recolor=RED); s.ship(10, 31); s.put("weasel-leap", 72, 25, recolor={"b": "o", "#": "o"}); s.put("weasel-leap", 81, 38, recolor={"b": "o", "#": "o"}); s.say(78, 55, "those below are safe")
def her2(s):
    s.wet(52, 10, 108, 52); s.put("umbrella-heron", 92, 31); s.wave(12, 31, 0, "g", 8, 74, 30); s.ship(12, 31); s.bolt([(74, 0), (70, 8), (77, 14), (71, 22), (78, 30)]); s.bolt([(71, 22), (64, 30), (68, 38)]); s.say(80, 57, "lightning, at any time")
SHEETS.append(("lands-41-60.png", "The City under the Sand, the Storm", [
    ("The Jerboa", "41-50, the City", "b", "It hops in zigzag, and each third hop kicks up a heap of sand behind it: it builds its own cover, and smothers the room.", {"name": "jerboa"}, (jer1, jer2), ("It stops behind a heap, and throws sand from there.", "Red turns a heap into a window, and blue goes through.")),
    ("The Mirror Beetle", "41-50, the City", "b", "Shut, it is a mirror that walks: what you fire comes off it aslant. It opens its wing cases to fly at you.", {"name": "mirror-beetle"}, (bee1, bee2), ("Shut: use it to hit somebody else round a corner.", "Open, for two seconds: its body is blue, and bare.")),
    ("The Rainworm", "51-60, the Storm", "r", "Cut, it makes two, each on its way to you, and fast where the ground is wet. Two halves that meet are whole again.", {"name": "rainworm"}, (worm1, worm2), ("On wet ground it runs, and its halves too.", "Dry the ground with red first. Or lightning: both halves at once.")),
    ("The Umbrella Heron", "51-60, the Storm", "g", "It walks, stops, and opens its wings all round: a white umbrella, and its pack stays under it.", {"name": "umbrella-heron"}, (her1, her2), ("Four seconds open: nothing gets in, and nobody comes out.", "Wings shut, green breaks it. In a puddle, lightning does.")),
]))
# ---- 61-70
def ghost(s, x, y):
    s.ring(x, y, 4.6, LINE, .7); s.ring(x, y, 2, LINE, .4)
def flea1(s):
    s.ship(16, 34); s.put("flea", 96, 42); s.arrow([(92, 34), (76, 12), (58, 24)], DIM, True); s.d.ellipse([v * P for v in (49, 30, 61, 36)], fill=(46, 48, 62)); s.put("flea", 56, 16); s.arrow([(52, 26), (40, 20), (26, 31)], DIM, True); s.ring(20, 34, 9, dash=True); s.say(70, 50, "its shadow"); s.arrow([(64, 47), (58, 38)], DIM, head=False)
def flea2(s):
    s.ship(14, 31); s.wave(14, 31, 0, "g", 7, 62, 32); s.put("flea", 62, 31); s.ring(62, 31, 10, dash=True); ghost(s, 78, 31); s.say(90, 42, "the late one"); s.say(56, 48, "landed: one second"); 
def bal1(s):
    s.rock(44, 0, 62, 40); s.water(44, 40, 62, 62); s.ship(20, 34); s.put("balloons", 54, 24); s.put("weasel-leap", 30, 52, recolor=GRN); s.arrow([(100, 20), (82, 14), (64, 18)], DIM, True, head=False); s.arrow([(46, 32), (34, 44)], DIM); s.say(86, 31, "over walls"); s.say(86, 38, "and ditches")
def bal2(s):
    s.water(56, 0, 82, 62); s.wave(14, 24, 0, "b", 6, 58, 18); s.ship(14, 24); s.put("balloons", 70, 30, recolor={"r": "."}); s.bits(76, 21, "r", 8, 6); s.arrow([(70, 42), (70, 55)]); s.say(96, 24, "two gone:"); s.say(96, 31, "it comes down")
# ---- 71-80
def lynx1(s):
    s.ship(14, 31); s.put("lynx", 52, 18, only="#"); s.put("lynx", 84, 44, only="#"); s.say(56, 29, "eyes, and nothing else"); s.arrow([(44, 20), (30, 26)], DIM, True); s.say(40, 54, "quiet: it goes right through you")
def lynx2(s):
    s.wave(12, 31, 0, "b", 6, 62, 24); s.ship(12, 31); s.put("lynx", 60, 31); s.arrow([(50, 24), (40, 17), (26, 24)]); s.put("lynx", 98, 52, only="#"); s.say(66, 44, "called: it is there, and leaps")
def sq1(s):
    s.rock(96, 0, 112, 20); s.rock(96, 42, 112, 62); s.ship(20, 31); s.put("squirrel", 62, 31, flip=True); s.arrow([(28, 31), (52, 31)], DIM, True, head=False); s.arrow([(74, 31), (104, 31)]); s.d.ellipse([v * P for v in (67, 27, 73, 33)], fill=(24, 24, 32), outline=LINE, width=P // 2); s.say(64, 44, "one of your bombs"); s.say(103, 38, "burrow")
def sq2(s):
    s.wave(18, 31, 0, "r", 8, 66, 40); s.ship(18, 31); s.bits(68, 31, "r", 10, 9); s.d.ellipse([v * P for v in (78, 27, 86, 35)], fill=(24, 24, 32), outline=LINE, width=P // 2); s.ring(82, 31, 8, dash=True); s.say(82, 45, "yours again")
SHEETS.append(("lands-61-80.png", "The Fair, the Unseen Wood", [
    ("The Flea", "61-70, the Fair", "g", "It leaps onto the place where you are. In the air nothing reaches it; its shadow says where it lands.", {"name": "flea"}, (flea1, flea2), ("Three leaps in a row, then a rest. It shoves as it lands.", "It leaps at the nearer of you two: have the late one draw it.")),
    ("The Bunch of Balloons", "61-70, the Fair", "bgr", "It carries a weasel over walls and ditches, and sets it down behind you. A balloon for each color.", {"name": "balloons"}, (bal1, bal2), ("Nothing stops it: watch what goes over the wall.", "Two gone, it comes down on the spot. Over water, it drowns.")),
    ("The Lynx", "71-80, the wood", "b", "It is only there while a wave touches it, and two seconds after. Till then, two eyes: no harm to it, none to you.", {"name": "lynx"}, (lynx1, lynx2), ("Keep quiet, and it cannot touch you.", "Call one at a time, from far: blue is narrow, red wakes all.")),
    ("The Squirrel", "71-80, the wood", "r", "It does not wound. It takes one of your bombs for a nut, and runs home with it.", {"name": "squirrel"}, (sq1, sq2), ("In its burrow, the bomb is gone.", "Break it on the way, and the bomb is there to be picked up.")),
]))
# ---- 81-90
def cat1(s):
    s.leaves(44, 8, 66, 30, "b"); s.ship(10, 44); s.put("caterpillar", 92, 20); s.put("caterpillar", 34, 42, recolor={"g": "b"}); s.arrow([(83, 20), (68, 20)], DIM, True); s.arrow([(50, 31), (42, 36)], DIM); s.say(94, 32, "came in green"); s.say(44, 54, "comes out blue, and faster")
def cat2(s):
    s.leaves(62, 18, 86, 44, "r"); s.wave(12, 31, 0, "r", 7, 60, 34); s.ship(12, 31); s.put("caterpillar", 102, 31); s.say(74, 52, "a tree you turned red"); s.say(74, 9, "choose what it will eat")
TRAIL = (40, 110, 255)
def trail(s, pts, c="b"):
    for x, y in curve(pts)[::1]: s.d.ellipse([v * P for v in (x - 1.6, y - 1.6, x + 1.6, y + 1.6)], fill=tuple(v // 2 for v in C[c]))
    for x, y in curve(pts)[::3]: s.d.ellipse([v * P for v in (x - .6, y - .6, x + .6, y + .6)], fill=C[c])
def sn1(s):
    s.wave(40, 31, 0, "r", 7, 30, 40); s.wave(40, 31, 0, "b", 30, 62, 32, wl=66); trail(s, [(22, 10), (46, 6), (66, 14), (72, 32), (64, 50), (44, 56)]); s.ship(40, 31); s.put("painter-snail", 22, 12); s.say(88, 7, "red goes in, blue out")
def sn2(s):
    trail(s, [(62, 8), (84, 10), (94, 26), (86, 44), (66, 52)]); s.wave(18, 31, 10, "r", 7, 46, 36); s.ship(18, 31, 10); s.put("painter-snail", 58, 48); s.say(30, 54, "on its own side")
# ---- 91-100
def hu1(s):
    s.wave(12, 31, 0, "r", 7, 58, 36); s.ship(12, 31); s.put("hushling", 70, 31); s.arrow([(60, 41), (44, 42)], DIM); s.say(74, 44, "red alone: swallowed")
def hush_open(s, x, y, c):
    for k in range(3): s.d.rectangle([v * P for v in (x - 3, y - 3.6 + 3 * k, x + 7, y - 2.2 + 3 * k)], fill=c)
def hu2(s):
    s.wave(12, 31, 0, "r", 7, 42, 30); s.wave(12, 31, 0, "b", 48, 62, 16); s.ship(12, 31); s.put("hushling", 70, 31); hush_open(s, 69, 31, (235, 50, 40)); s.say(74, 46, "blue first, then red"); s.say(74, 15, "it parts, for two seconds")
def pair(s, x, y, rot=0):
    if rot == 0: s.put("paired-birds", x - 3, y); s.put("paired-birds", x + 4, y, flip=True, recolor=RED)
    else: s.put("paired-birds", x, y + 4, rot=270); s.put("paired-birds", x, y - 3, rot=270, flip=True, recolor=RED)
def bi1(s):
    s.ship(14, 31); pair(s, 84, 31, 1); s.arrow([(76, 31), (58, 31)], LINE); s.put("paired-birds", 46, 46, rot=270); s.put("paired-birds", 46, 15, rot=270, flip=True, recolor=RED, dim=.4); s.ring(46, 15, 9, dash=True); s.arrow([(46, 38), (46, 26)], C["b"], True); s.say(70, 47, "sings the other"); s.say(70, 53, "back to life"); s.say(66, 9, "broken")
def bi2(s):
    s.wave(14, 31, -20, "b", 6, 46, 15); s.wave(14, 31, 24, "r", 6, 46, 16, wl=30); s.ship(14, 31); s.bits(66, 14, "b", 9, 8); s.bits(66, 50, "r", 9, 8); s.say(92, 31, "within three seconds")
def birds(im, y):
    a, b = sprite("paired-birds", z=18), sprite("paired-birds", z=18, flip=True, recolor=RED)
    im.paste(a, (20 + 136 - a.width + 18, y + 82), a); im.paste(b, (20 + 136 - 18, y + 82), b)
SHEETS.append(("lands-81-100.png", "The Borrowed Garden, the country of the Silence", [
    ("The Caterpillar", "81-90, the garden", "bgr", "It goes from tree to tree, and takes the color of the last one it ate. Each tree makes it faster.", {"name": "caterpillar"}, (cat1, cat2), ("The tree it ate is bare for a while: no color to borrow there.", "It takes what you give it: turn the tree, and you know its color.")),
    ("The Garden Snail", "81-90, the garden", "r", "It goes round you, and its trail acts as leaves do: a wave that crosses it comes out in the color of the trail.", {"name": "painter-snail"}, (sn1, sn2), ("Inside the ring, no red gets out. The trail lasts eight seconds.", "Be quick, or cross the line: one flies over it.")),
    ("The Hushling", "91-100, the Silence", "r", "It carries a piece of hush on its back: a voice that is alone is swallowed, the other one then goes through.", {"name": "hushling"}, (hu1, hu2), ("It hides others too: who stands by it is not heard.", "Say the other color first. For a blue head: red, then blue.")),
    ("The Paired Birds", "91-100, the Silence", "br", "One wing and one eye each: they fly as one. Break one, and the other sings it back to life.", {"name": "paired-birds", "rows": birds}, (bi1, bi2), ("Alone, a bird limps on the ground, and sings for three seconds.", "Blue and red, close together: both, or none.")),
]))
want = sys.argv[1:]
for f, t, c in SHEETS:
    if not want or any(w in f for w in want): sheet(f, t, c)
