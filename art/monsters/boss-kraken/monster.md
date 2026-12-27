# The Kraken

![The Kraken](concept.png)

## Idea

All its arms in one water, then one bolt.

## Inspiration

The seas of Norway. Erik Pontoppidan, bishop of Bergen, *The Natural History of Norway*: in Danish **1752 (part 1) and 1753 (part 2, where the kraken is)**, in English 1755. `bosses8.md` says "1750s": right. His words, as Henry Lee quotes them (1883), gave the drawing: its back "looks at first like *a number of small islands*, surrounded with something that floats and fluctuates like sea-weeds"; its arms stand up "as high and as large as the masts of middle-sized vessels"; it colors the water, "thick and turbid". So: islets and weed on a great soft back, arms like masts, ink. That it comes into a harbor with the tide is ours: not found in what was read of him. The animal behind it is the giant squid; ours has the flat pupil of an octopus. No ship, no beak, no copy of the famous engraving of 1801 (an octopus that holds a ship).

## Fight

As in `target/design/bosses8.md`. In short:

- **Weak points**: a pad of broad suckers at the root of each arm: two **blue**, two **green**, two **red**; then its eye, **red**.
- Up: the pad is bare in front and on both sides. Lying or sweeping: on both sides.
- Its lid: two folds that meet, a thin red line. Open: a red eye with a flat pupil.

## Letters and colors

- `b`, `g`, `r` suckers, the eye; `#` skin, edges; `o` spots, islets, weed, folds.
- **Without color**, *here by the number of suckers*: blue seven small ones on a round pad, green three in a row on a notched pad, red two large ones on a square pad.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 50.

![Lid shut](shape.png) ![Eye open](shape-open.png) ![An arm up](shape-arm.png) ![Green](shape-arm-green.png) ![Red](shape-arm-red.png) ![Lying](shape-arm-lies.png) ![Sweeping](shape-arm-green-sweeps.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 115 by 94 | (59, 50) | the head, lid shut. `r` only a line, (57, 60, 61, 74) |
| `shape-open` | 115 by 94 | (59, 50) | its eye open. `r` (44, 55, 74, 81), 30 by 26: front 73 % |
| `shape-arm` | 60 by 134 | (16, 51) | blue, up. `b` (5, 44, 27, 62), 22 by 18: front 100 %, sides 83 and 94 % |
| `shape-arm-lies` | 60 by 134 | (16, 51) | blue, fallen. Sides 72 and 78 % |
| `shape-arm-sweeps` | 60 by 134 | (16, 51) | blue, leaning out toward the right of the drawing. Sides 67 and 83 % |
| `shape-arm-green` | 60 by 134 | (16, 51) | `g` (3, 42, 29, 63), 26 by 21: front 100 % |
| `shape-arm-green-lies` | 60 by 134 | (16, 51) |  |
| `shape-arm-green-sweeps` | 60 by 134 | (16, 51) |  |
| `shape-arm-red` | 60 by 134 | (16, 51) | `r` (2, 40, 30, 66), 28 by 26: front 100 % |
| `shape-arm-red-lies` | 60 by 134 | (16, 51) |  |
| `shape-arm-red-sweeps` | 60 by 134 | (16, 51) |  |

## Joints and centers

- **Six arms, one head: seven bodies**, each turned round its point. Of an arm the point is its root, in the middle of its basin: it stays there in the three poses.
- *Lying*, the tip is 82 cells in front of the point; the lane begins at the root. *Sweeping*, the tip is 43 to the right and 64 in front, 77 away: turn the body a quarter about the root. For the arm that comes the other way, the mirrored poses (`MIRRORED`).
- An arm up is best turned with its front to the player: slowly, as one that looks.
- Head: its point in the middle of the middle basin; its own six stumps of arms are drawn, they do not move. It fills a basin of 16 blocks across.
- Fades to show it goes under: from tip to root, 1.2 s.

## To integrate it

- It has: necks and their sweeps, strikes, `swims.rs`, larger room.
- It lacks: arms that come and go, struck by the water they stand in. Bubbles and shadows are not drawn here: circles of light and `shade`, as others have.
- 60 by 134 for an arm: one box for three poses, most of it empty. The head is 115 by 94 with weed and stumps, 84 by 66 without: two sizes over 130 by 110 are meant.
