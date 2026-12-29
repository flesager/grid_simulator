# The Dahu

![The Dahu](concept.png)

## Idea

Keep quiet, let it pass, and call.

## Inspiration

The Alps, the Jura, the Pyrenees, and from the Vosges to Provence: a goat with the legs of one side shorter. Checked: **two sorts**, by the side of the short legs, one going round with the clock, the other against it (*dextrogyre*, *levogyre*); **stand behind it and call, it turns round and rolls down** is told as such; so are the sack, the night, the novice left alone. *Where and when it began, nobody knows*: "since always" is our word, not a fact. It has been drawn often and is nobody's; the white one on skis, of the winter games of 1968, is not ours. **Ours**: seen from above, the two short legs lie toward the hill and the two long ones stretch down the slope, so the joke is read in one look; a forelock over its horns, eyes that look two ways, a blade of grass.

## Fight

As in `target/design/bosses10.md`. In short:

- **It runs** with the hill on the right of the drawing. *Ears up* (`shape`): it has heard you. *Ears down* (`shape-down`), against its cheeks: count to two.
- **Called**: `shape-thinks`. It has turned round; its long legs are folded on the hill's side, its short ones hang in the air. Then `shape-back`: on its back at the wall, all bare.
- **Not called**: it comes back up sideways after a butt (`shape-climbs`), the next part alone *on the low side*, the left of the drawing.
- *Horns gone*: two stubs, no forelock. *Flank gone*: a shorn patch. They stay so in every pose.
- **Stage 3, the other way round: mirror the files**, left to right. A mirror image is exact, short legs and all; no other drawing is needed.

## Level

76, short, one joke.

## Letters and colors

- `b` horns, `g` flank, `r` belly; `#` edges, hooves, beard, horn tips; `o` coat, legs, the shorn patch.
- **Without color**, as in the last chapters: blue, thin lines; green, three bars; red, two wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![Ears up](shape.png) ![Ears down](shape-down.png) ![Stage 2](shape-green.png) ![Stage 3](shape-red.png) ![It kicks](shape-kicks.png) ![It butts](shape-butts.png) ![It thinks](shape-thinks.png) ![Its horns](shape-climbs.png) ![Its flank](shape-climbs-green.png) ![Its belly](shape-climbs-red.png) ![On its back](shape-back.png) ![A marmot](shape-marmot.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 70 by 90 | (38, 40) | runs, ears up; stage 1 |
| `shape-green` | 70 by 90 | (38, 40) | stage 2, no horns |
| `shape-red` | 70 by 90 | (38, 40) | stage 3, no horns, its flank shorn |
| `shape-down` | 70 by 90 | (38, 40) | runs, ears down |
| `shape-down-green` | 70 by 90 | (38, 40) | stage 2 |
| `shape-down-red` | 70 by 90 | (38, 40) | stage 3 |
| `shape-kicks` | 70 by 90 | (38, 40) | a long leg flung out downhill: stones |
| `shape-kicks-green` | 70 by 90 | (38, 40) | stage 2 |
| `shape-kicks-red` | 70 by 90 | (38, 40) | stage 3 |
| `shape-butts` | 70 by 90 | (38, 40) | head down, ears back: it charges to the front |
| `shape-butts-green` | 70 by 90 | (38, 40) | stage 2 |
| `shape-butts-red` | 70 by 90 | (38, 40) | stage 3 |
| `shape-whistles` | 70 by 90 | (38, 40) | its mouth round: the marmots come |
| `shape-whistles-green` | 70 by 90 | (38, 40) | stage 2 |
| `shape-whistles-red` | 70 by 90 | (38, 40) | stage 3 |
| `shape-thinks` | 70 by 90 | (38, 40) | turned round, it thinks; **here the hill is on the left** |
| `shape-thinks-green` | 70 by 90 | (38, 40) | stage 2 |
| `shape-thinks-red` | 70 by 90 | (38, 40) | stage 3 |
| `shape-climbs` | 70 by 90 | (38, 40) | back up the hill, sideways: its horns. `b` (25, 38, 44, 60), 19 by 22: front left 50 %, left 59 % |
| `shape-climbs-green` | 70 by 90 | (38, 40) | its flank. `g` (22, 20, 45, 46), 23 by 26: front left 33 %, left 88 %, behind left 33 % |
| `shape-climbs-red` | 70 by 90 | (38, 40) | its belly. `r` (18, 18, 45, 49), 27 by 31: front left 47 %, left 94 %, behind left 47 % |
| `shape-back` | 70 by 90 | (38, 40) | on its back, *the wall on the left*: all bare on the right, the horns in front as well. `r` (24, 9, 50, 42), 26 by 33: right 58 %, front right 31 %. `g` (32, 32, 56, 54), 24 by 22: behind right 79 %, right 82 %. `b` (24, 75, 50, 90), 26 by 15: behind right 38 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 54 % |
| `shape-back-green` | 70 by 90 | (38, 40) | stage 2. `r` (24, 9, 50, 42), 26 by 33: right 58 %, front right 31 %. `g` (32, 32, 56, 54), 24 by 22: behind right 79 %, right 82 % |
| `shape-back-red` | 70 by 90 | (38, 40) | stage 3. `r` (24, 9, 50, 42), 26 by 33: behind right 20 %, right 64 %, front right 34 % |
| `shape-stone` | 8 by 8 | (4, 4) | a stone |
| `shape-marmot` | 22 by 23 | (11, 11) | a marmot in its hole, its face to the front |

## Joints and centers

- One body; its point is the middle of its back, between the four legs.
- Hooves of the low side 23 to 26 cells from the point, of the hill's side 14 to 15: at 78 from the middle of the hill of 66 across, 30 cells of ground are left between.
- With front downward and the hill on the right, it goes round *against the clock* on the screen. Mirrored, with it.
- Stones leave from the raised hoof, 34 cells to the left of the point and 13 behind it.

## To integrate it

- It has: goes round, fans, eye and dash, on its back.
- It lacks: a call from behind, after a silence.
- Running it is 48 by 65 with its legs (50 by 36 said the text); on its back 58 by 90 with legs and horns, which makes the box. **On its back it needs 27 cells between the point and the wall**, and 50 in front.
- `climbs`: keep its orientation as it runs, and slide it toward the hill; the player is on the low side.
- `back`: turn it so that the left of the drawing is at the wall.
- `thinks`: turn it by half first; then the hill is on its left.
- It is not aloft: before the opening its coat reflects.
