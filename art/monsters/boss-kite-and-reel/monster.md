# The Kite and its Reel

![The Kite and its Reel](concept.png)

## Idea

What flies cannot be hurt. What holds it can, knot after knot.

## Inspiration

An object: the fighting kites of many countries, whose lines cut each other. Ours: a kite shaped and painted as a skate, flown by no one, from a reel left on a jetty. Its face is not that of any known kite tradition.

## Fight

- **Movement**: the kite glides over the room, a shadow under it; the reel stays on its jetty.
- **Attack**: the kite dives along a lane, wall to wall. Its line sweeps round and shoves.
- **Weak points**: three knots along the line, **blue**; then the reel, **green**.
- **Stages**: each knot gone, the line is shorter: the kite flies lower and faster, and nearer to its reel. No knot left, the reel turns by itself, and can be broken. At the end the line snaps, and the kite flies away.
- **What the player must understand**: follow the string down.

## To integrate it

- **Several bodies**: the kite, out of reach, only a shadow for waves; three knots; the reel.
- The line, the tail and the jetty are drawn only: one flies over them.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them.

![In the game's cells](shape.png)

`shape.txt`: **130 by 110** cells, five bodies laid side by side, on purpose: each has its place in the fight, not in the drawing. Cut by the game's own `drawing.rs`, in a private copy: it loads.

| Piece | Letter | Within | Role | Body | Turns round |
|---|---|---|---|---|---|
| kite | `#` | (0, 0, 76, 74) | armor | 0 | (37, 34) |
| first knot | `b` | (80, 0, 103, 28) | limb | 1 | (93, 14) |
| second knot | `b` | (103, 14, 130, 42) | limb | 2 | (113, 28) |
| third knot | `b` | (103, 44, 130, 72) | limb | 3 | (117, 58) |
| reel | `g` | all | core | 4 | (98, 92), the middle of the drum |
| frame | `#` | (76, 74, 130, 110) | armor, falls with the reel | 4 | |

- **Kite**, 74 by 69, front downward: its nose. Its eyes are near the nose, it dives toward what it looks at. Always aloft but at the end of a dive, a shadow for waves. Its lane: 37 cells each side.
- **Knots**, 18 by 28 each, all blue, open from everywhere: the line goes through their middle from left to right; turn them along it.
- **Reel**: the drum is 32 by 30, open in front and behind along all its width, shut on its two sides by the flanges. Handle on the right.
- **What comes off**: a knot, alone. Order: the first is the nearest to the kite.

**What moves.** The kite flies; the reel never leaves its jetty; the knots hang on the line, at 0.35, 0.55 and 0.75 of the way from the kite to the reel: they swing as it flies. A knot broken, the line is a third shorter.

**What is missing in the kit**

- **The line**: a curve from the nose of the kite to the reel, that sags by a tenth of its length, and three bodies set along it at each tick. The necks of the Hydra are near this. If moving three bodies each tick is too dear: every third tick.
- Drawn by the code: the line, 1.3 cells wide, pale; the tail of the kite, from its other end, a wave with three bows, that trails behind it; the jetty, under the reel, as decor. None is in the shape. See `target/design/bosses21-shapes-2.png`.
- **A dive along a lane** by one body while the others stay: `Leap` moves the whole boss, `Lane` strikes a ground.
- The line shoves: a wind along it would do.
- Knots and reel must push the player aside, never pin her against the wall: keep the reel 30 cells from it.

**Changed from the concept**: the kite is straight, without its tail nor its bridle; the reel lies flat, its flanges left and right instead of front and back, for the green to be open in front.
