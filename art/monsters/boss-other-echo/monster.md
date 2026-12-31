# The Other Echo

![The Other Echo](concept.png)

## Idea

It does what you did. Sing at nobody, and wait.

## Inspiration

The clipped trees of old gardens, and Ovid. Checked: Pliny the Younger describes box clipped into *figures of animals that face each other*, and into letters, the name of the master or of the gardener (*Letters*, V, 6, about the year 100); so men and beasts in box are older than any garden of today. Ovid, *Metamorphoses* III, 356 to 401 (Kline's translation): Echo "cannot be silent when others have spoken, nor learn how to speak first herself"; Juno left her the last words only. **The text has it right.** *One thing more, that fits*: at the end her bones become stone and only the voice is left. This one is the other way round: a body, and no voice of its own.

**Ours**: our own Echo, drawn from `echo.rs`, four times as large, *seen in a glass*, small head left of the drawing, big one right. Its small head is all needles, its big one all hands, its body ovals: the leaves of the garden. **Kept away from**: the clipped figures of a well-known film with a gardener who has blades for hands; walking trees and tree-men of films and comics; the dark twin of the hero that many games have. *So*: no scissors, no trunk with a face, not black against white: gray leaves, lids, a shy look; and it is not wicked.

## Fight

As in `target/design/bosses12.md`. In short:

- **It flies** (`shape`), four eyes open. *One key*: `sings-small` or `sings-big`: that head has its eyes shut, *the other one watches*. Nothing to hit.
- **Both keys**: `sings-both`: all eyes shut, both mouths round, wings to the front, its tail unrolled and its leaves folded back: *every bead that is left is bare*. The order from the end of the tail: blue, red, blue, red, and its heart, green, behind its heads.
- **It comes itself**: leaves up, `rushes`: longer, narrow, tail straight behind. Then `shakes`: small head to one side, *the next bead alone, bare*, brought round where one can get at it.
- *What is gone*: the tail ends in a cut twig, one bead sooner. **Its beads are counted as one counts one's own.**
- **The end**: `looks`, its small head to one side; then `guards`, in the way in. Its leaves turn green in the game, not in a file.

## Level

99, the longest: one has learned to answer; here one learns that one is answered.

## Letters and colors

- `b`, `g`, `r` its beads; `#` edges of clipped leaves, lids, lips; `o` leaves, holes, eyes.
- **Its two heads differ without color**: the size, and needles against hands (large in the picture; in cells, on the beads that are shut: a small fir, or a star).
- *At the end*: `o` cells 30 % of green over (30, 30, 30), one more leaf's width each quarter of a second, from the heads to the tail.
- **Without color**: blue, five thin lines; green, three bars; red, two wide bars; **violet, a single one, the widest**: one more wave gone each time, as in the sign (3, 2, 1, a half). What is gone, a sewn or mended place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 90.

![It flies](shape.png) ![The small one sings](shape-sings-small.png) ![The big one sings](shape-sings-big.png) ![Both: blind](shape-sings-both.png) ![Three left](shape-sings-both-three.png) ![Its heart](shape-sings-both-one.png) ![After a rush](shape-shakes.png) ![The next one](shape-shakes-four.png) ![Its heart](shape-shakes-one.png) ![It rushes](shape-rushes.png) ![It looks at you](shape-looks.png) ![In your place](shape-guards.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 93 by 87 | (31, 59) | it flies, leaves shut; whole, five beads |
| `shape-four` | 93 by 87 | (31, 59) | four left |
| `shape-three` | 93 by 87 | (31, 59) | three left |
| `shape-two` | 93 by 87 | (31, 59) | two left |
| `shape-one` | 93 by 87 | (31, 59) | its heart alone |
| `shape-sings-small` | 93 by 87 | (31, 59) | its small head sings, the big one watches; whole, five beads |
| `shape-sings-small-four` | 93 by 87 | (31, 59) | four left |
| `shape-sings-small-three` | 93 by 87 | (31, 59) | three left |
| `shape-sings-small-two` | 93 by 87 | (31, 59) | two left |
| `shape-sings-small-one` | 93 by 87 | (31, 59) | its heart alone |
| `shape-sings-big` | 93 by 87 | (31, 59) | its big head sings, the small one watches; whole, five beads |
| `shape-sings-big-four` | 93 by 87 | (31, 59) | four left |
| `shape-sings-big-three` | 93 by 87 | (31, 59) | three left |
| `shape-sings-big-two` | 93 by 87 | (31, 59) | two left |
| `shape-sings-big-one` | 93 by 87 | (31, 59) | its heart alone |
| `shape-sings-both` | 93 by 87 | (31, 59) | blind, open; whole, five beads. `b` (48, 2, 67, 19), 19 by 17: behind 84 %, behind right 80 %, front 32 %, behind left 52 %. `r` (71, 3, 93, 33), 22 by 30: behind 86 %, behind right 100 %, right 100 %, front right 66 %, behind left 41 %. `r` (15, 6, 45, 28), 30 by 22: behind 90 %, behind right 57 %, front right 21 %, front left 50 %, left 91 %, behind left 100 %. `g` (19, 33, 43, 61), 24 by 28: left 54 %, behind left 60 %. `b` (74, 37, 93, 53), 19 by 16: behind right 40 %, right 81 %, front right 100 %, front 100 %, front left 20 % |
| `shape-sings-both-four` | 93 by 87 | (31, 59) | four left. `b` (48, 2, 67, 19), 19 by 17: behind 84 %, behind right 80 %, front right 29 %, front 32 %, behind left 52 %. `r` (71, 3, 93, 33), 22 by 30: behind 86 %, behind right 100 %, right 100 %, front right 83 %, front 77 %, behind left 41 %. `r` (15, 6, 45, 28), 30 by 22: behind 90 %, behind right 57 %, front right 28 %, front left 50 %, left 91 %, behind left 100 %. `g` (19, 33, 43, 61), 24 by 28: right 36 %, left 54 %, behind left 60 % |
| `shape-sings-both-three` | 93 by 87 | (31, 59) | three left. `b` (48, 2, 67, 19), 19 by 17: behind 84 %, behind right 100 %, right 100 %, front right 67 %, behind left 52 %. `r` (15, 6, 45, 28), 30 by 22: behind 90 %, behind right 57 %, front right 28 %, front left 50 %, left 91 %, behind left 100 %. `g` (19, 33, 43, 61), 24 by 28: right 57 %, left 54 %, behind left 60 % |
| `shape-sings-both-two` | 93 by 87 | (31, 59) | two left. `r` (15, 6, 45, 28), 30 by 22: behind 97 %, behind right 80 %, right 73 %, front right 28 %, front left 50 %, left 91 %, behind left 100 %. `g` (19, 34, 43, 61), 24 by 27: behind right 67 %, right 56 %, left 56 %, behind left 60 % |
| `shape-sings-both-one` | 93 by 87 | (31, 59) | its heart alone. `g` (19, 33, 43, 61), 24 by 28: behind 100 %, behind right 96 %, right 57 %, left 57 %, behind left 92 % |
| `shape-shakes` | 93 by 87 | (31, 59) | after its rush, the next bead bare; whole, five beads. `b` (55, 46, 74, 64), 19 by 18: behind 21 %, behind right 60 %, right 89 %, front right 100 %, front 89 % |
| `shape-shakes-four` | 93 by 87 | (31, 59) | four left. `r` (45, 32, 74, 55), 29 by 23: behind 52 %, behind right 82 %, right 96 %, front right 90 %, front 59 % |
| `shape-shakes-three` | 93 by 87 | (31, 59) | three left. `b` (41, 21, 60, 39), 19 by 18: behind 89 %, behind right 100 %, right 100 %, front right 90 %, behind left 62 % |
| `shape-shakes-two` | 93 by 87 | (31, 59) | two left. `r` (16, 18, 46, 40), 30 by 22: behind 100 %, behind right 100 %, right 91 %, front right 47 %, front left 31 %, left 95 %, behind left 100 % |
| `shape-shakes-one` | 93 by 87 | (31, 59) | its heart alone. `g` (19, 33, 43, 61), 24 by 28: behind 100 %, behind right 92 %, right 57 %, left 57 %, behind left 92 % |
| `shape-rushes` | 93 by 87 | (31, 59) | it comes itself; whole, five beads |
| `shape-rushes-four` | 93 by 87 | (31, 59) | four left |
| `shape-rushes-three` | 93 by 87 | (31, 59) | three left |
| `shape-rushes-two` | 93 by 87 | (31, 59) | two left |
| `shape-rushes-one` | 93 by 87 | (31, 59) | its heart alone |
| `shape-looks` | 93 by 87 | (31, 59) | the end: it looks at you, head to one side |
| `shape-guards` | 93 by 87 | (31, 59) | the end: in the way in, wings open |
| `shape-leaf-needle` | 10 by 10 | (5, 5) | a leaf it sheds |
| `shape-leaf-hand` | 8 by 9 | (4, 5) | another |
| `shape-leaf-oval` | 10 by 11 | (6, 6) | another |

## Joints and centers

- Its point is the middle of its body, as Echo's. Mouths: small (-15, 14), big (14.4, 17) from it; 18 and 20 in `sings-both`.
- The end of its tail trails: in the game, let `rushes` follow by 3 degrees a tick, no more.
- Files are named by how many beads are *left*, for the colors come back: `-four` is without the last blue one, `-one` is the heart alone.

## To integrate it

- It has: one's track (`Images`, `Late`), dash, rings, darts, beads one after the other.
- It lacks: turned through the middle; blind for as long as one sang.
- **Sizes**: 60 by 58 with its tail rolled (46 by 50 said the text: that is its body alone, 47 by 46); rushing 44 by 84; **open 92 by 85**, for five beads that can be hit are 72 cells of tail. With fewer it gets smaller: 92 by 85, 66 by 85, 60 by 81, 60 by 54.
- **So, for the trick**: its tail goes to the right of the drawing. If that side is a wall, *lay the file mirrored*: the heads change sides for 4 seconds, nobody will mind; or keep its middle 64 from that wall, 60 from the one behind it.
- **Heart**: open from behind and from both sides, *not from the front*: it sings at where one was, and one is elsewhere by then. While the tail is there, only from the sides (54 to 57 %): it is the last to go in any case. *Let the beads break in their order only*, as the Magpie's.
- `shakes`: turn it so that the bead looks at the player: blue to the front right, red to the right, blue to the right behind, red and the heart from behind.
- **The page**: nothing to correct.
- Programs: `c99.py`, `t_otherecho96.py`.
