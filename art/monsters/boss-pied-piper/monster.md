# The Pied Piper

![The Pied Piper](concept.png)

## Idea

Change the tune between him and you.

## Inspiration

The tale of Hamelin. Checked: a window in the town's church told it from about 1300 on (it was lost in 1660), and gave *26 June 1284*; **the rats came into it only in the middle of the 16th century** (the Zimmern chronicle, about 1559 to 1565). The thousand guilders, and the fifty they offered, are in Robert Browning's poem of 1842, which is in the public domain; the old tellings name no such sum. *So "1284" and "a thousand guilders" are not from the same century*: right for a tale, not to be called history. Browning's coat is half yellow, half red: ours is half dull blue with lozenges, half dull red with stripes. **What he did next is neither told nor drawn, and there is no child in any picture.** **Ours**: a tall felt hat, a feather, a card on his pipe that says the tune. After no illustrator.

## Fight

As in `target/design/bosses11.md`. In short:

- **He pipes**: the card says the tune, 3 waves for blue, 1 for red. `pipes`, stage 1; `pipes-green`, stage 2; `pipes-red-blue-tune`, then `pipes-red-red-tune` when he changes halfway.
- **He bows** (`bows`): the next part alone in front: his feather falls over his hat; his coat opens; his purse is turned out, and is empty.
- **The rats turn round** (`down`): *he is under them*, all that is left bare: feather left, purse in front, coat right. **Six rats are in the drawing**: put the two others beside him, `rat-*-sits`.
- Before that they stop and sit up: `rat-*-sits` for all eight, half a second.
- `turns` for the circle, `jigs` and `jigs-2` for the notes, `hits` with his pipe.
- *Feather gone*: a broken quill at his hat, in every pose. *Coat gone*: a sewn place on its left skirt.

## Level

88, the bandstand: somebody else's voice, through a tree one has taught.

## Letters and colors

- `b` feather, or a rat; `g` the lining of his coat; `r` his purse, or a rat; `#` edges, skin, pipe, marks of the coat; `o` coat, hair, holes.
- **His coat**: `o` cells left of the point 30 % of blue, right of it 30 % of red, *but not those inside a weak part*. Without color: lozenges, and stripes.
- `rat-blue` while the tune is blue, `rat-red` while it is red; the same signs as the parts.
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a sewn place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![He walks](shape.png) ![Stage 3](shape-red.png) ![He pipes blue](shape-pipes.png) ![He pipes red](shape-pipes-green.png) ![On his heel](shape-turns.png) ![A jig](shape-jigs.png) ![He hits](shape-hits.png) ![His feather](shape-bows.png) ![His coat](shape-bows-green.png) ![His purse](shape-bows-red.png) ![Under his rats](shape-down.png) ![Stage 3](shape-down-red.png) ![A rat](shape-rat-blue.png) ![It listens](shape-rat-blue-sits.png) ![A red one](shape-rat-red.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 67 by 70 | (30, 38) | he walks, step 1; stage 1 |
| `shape-green` | 67 by 70 | (30, 38) | stage 2, his feather snapped |
| `shape-red` | 67 by 70 | (30, 38) | stage 3, his coat sewn too |
| `shape-walks-2` | 67 by 70 | (30, 38) | step 2 |
| `shape-walks-2-green` | 67 by 70 | (30, 38) | stage 2 |
| `shape-walks-2-red` | 67 by 70 | (30, 38) | stage 3 |
| `shape-pipes` | 67 by 70 | (30, 38) | he pipes, stage 1: blue |
| `shape-pipes-green` | 67 by 70 | (30, 38) | stage 2: red |
| `shape-pipes-red-blue-tune` | 67 by 70 | (30, 38) | stage 3: blue first |
| `shape-pipes-red-red-tune` | 67 by 70 | (30, 38) | stage 3: then red |
| `shape-turns` | 67 by 70 | (30, 38) | he turns on his heel |
| `shape-turns-green` | 67 by 70 | (30, 38) | stage 2 |
| `shape-turns-red` | 67 by 70 | (30, 38) | stage 3 |
| `shape-jigs` | 67 by 70 | (30, 38) | a jig, one foot up |
| `shape-jigs-green` | 67 by 70 | (30, 38) | stage 2 |
| `shape-jigs-red` | 67 by 70 | (30, 38) | stage 3 |
| `shape-jigs-2` | 67 by 70 | (30, 38) | the other foot |
| `shape-jigs-2-green` | 67 by 70 | (30, 38) | stage 2 |
| `shape-jigs-2-red` | 67 by 70 | (30, 38) | stage 3 |
| `shape-hits` | 67 by 70 | (30, 38) | he hits with his pipe |
| `shape-hits-green` | 67 by 70 | (30, 38) | stage 2 |
| `shape-hits-red` | 67 by 70 | (30, 38) | stage 3 |
| `shape-bows` | 67 by 70 | (30, 38) | he bows: his feather. `b` (20, 51, 41, 66), 21 by 15: right 73 %, front right 91 %, front 95 %, front left 90 %, left 67 % |
| `shape-bows-green` | 67 by 70 | (30, 38) | the lining of his coat. `g` (18, 38, 42, 60), 24 by 22: front right 57 %, front 83 %, front left 54 % |
| `shape-bows-red` | 67 by 70 | (30, 38) | his purse, turned out. `r` (14, 43, 46, 64), 32 by 21: right 24 %, front right 89 %, front 100 %, front left 86 %, left 24 % |
| `shape-down` | 67 by 70 | (30, 38) | under his rats: all bare. `b` (0, 24, 15, 43), 15 by 19: behind 33 %, front left 100 %, left 100 %, behind left 86 %. `g` (43, 24, 63, 43), 20 by 19: behind 30 %, behind right 100 %, right 100 %, front right 67 %, front 25 %. `r` (14, 46, 46, 67), 32 by 21: right 29 %, front right 86 %, front 94 %, front left 89 %, left 29 % |
| `shape-down-green` | 67 by 70 | (30, 38) | stage 2. `g` (43, 24, 63, 43), 20 by 19: behind 30 %, behind right 100 %, right 100 %, front right 67 %, front 25 %. `r` (14, 46, 46, 67), 32 by 21: right 29 %, front right 86 %, front 94 %, front left 89 %, left 29 % |
| `shape-down-red` | 67 by 70 | (30, 38) | stage 3. `r` (14, 46, 46, 67), 32 by 21: right 29 %, front right 86 %, front 94 %, front left 89 %, left 29 % |
| `shape-rat-blue` | 23 by 31 | (9, 18) | a rat, blue, runs, step 1. `b` (3, 10, 16, 21), 13 by 11: behind 23 %, behind right 54 %, right 73 %, front right 36 %, front left 38 %, left 73 %, behind left 64 % |
| `shape-rat-blue-2` | 23 by 31 | (9, 18) | step 2. `b` (2, 10, 15, 21), 13 by 11: behind 23 %, behind right 57 %, right 73 %, front right 46 %, front left 36 %, left 82 %, behind left 54 % |
| `shape-rat-blue-sits` | 23 by 31 | (9, 18) | it sits up and listens. `b` (2, 15, 16, 28), 14 by 13: right 23 %, front right 71 %, front 100 %, front left 100 %, left 100 %, behind left 59 % |
| `shape-rat-red` | 23 by 31 | (9, 18) | a rat, red, runs, step 1. `r` (2, 10, 16, 21), 14 by 11: behind 21 %, behind right 62 %, right 82 %, front right 38 %, front left 31 %, left 64 %, behind left 62 % |
| `shape-rat-red-2` | 23 by 31 | (9, 18) | step 2. `r` (2, 10, 16, 21), 14 by 11: behind 21 %, behind right 62 %, right 64 %, front right 31 %, front left 38 %, left 82 %, behind left 62 % |
| `shape-rat-red-sits` | 23 by 31 | (9, 18) | it sits up and listens. `r` (1, 18, 17, 29), 16 by 11: right 36 %, front right 62 %, front 88 %, front left 100 %, left 100 %, behind left 50 % |
| `shape-note` | 11 by 13 | (4, 7) | a note of the jig |

## Joints and centers

- His point is the middle of his chest.
- **The end of his pipe**: (0, 22) when he pipes: the rings start there; (35, -9) when he hits.
- The rat's point is the middle of its back; its nose 13 in front, its tail 18 behind.

## To integrate it

- It has: prowls, a file along a lane, circles, rings.
- It lacks: whose tune is heard; eight small ones who change sides.
- **Sizes**: 41 by 66 with hat, feather and shoes (38 by 46 said the text; without them he is 36 by 44); under the rats 63 by 67.
- **A rat** is 14 by 10 without its head and tail, 31 long with them. *Red ones are too small for the big voice from afar* (red wants 28 by 20, K): let any color send them home in stage 2, or keep `rat-blue` throughout. That is yours to choose.
- `bows` and `down`: front to the player.
- In `down` the green part is free from the right and aslant, hardly from the front; the blue one from the left.
- The tree between him and the ship: the card on his pipe is the only place where stage 3 says which tune is on: do not cover it with the rings.
