# The Two Dyers

![The Two Dyers](concept.png)

## Idea

Dye one's tree in the other's color.

## Inspiration

The trades of the 13th century. Checked: in the towns wool dyers were licensed by color; *a dyer of red might not dye in blue, nor the other way round* (Pastoureau, *Blue*). Woad is of the cabbage family and its vats stank; madder is dug after about three years: the page is right on both. **Not confirmed**: the lawsuits over the river, and the devil painted blue for the merchants of red: Pastoureau is said to tell both, I found no page that quotes him. *Write "it is told"*, as the text does. And not everywhere: at Bristol, 1407, the same dyers worked in woad and in madder. **Ours**: both men, how they differ: one broad and bald, a cloth tied round his brow, a square beard, a bucket; one long, in a hood, a moustache that hangs, a paddle. *Two craftsmen of the same town and the same worth*; only work clothes of the time, no nation's costume, and nobody is the ugly one.

## Fight

As in `target/design/bosses11.md`. In short:

- **Red**: `red-warns` swings the bucket, `red-throws`, then `red-rests`, wringing his sleeve. **Blue**: `blue-warns`, the paddle over his shoulder, `blue-throws`, then `blue-rests`, leaning on it. *Stage 2: the same, and it is the apron.*
- **His tree is of the other color**: `points`, he marches over (`walks`), and both are `shouts`, front to front. *What is left hangs out on both sides*: his sleeve on the left of the drawing, his apron on the right. The front is the other man: one comes from the side or from aslant behind.
- **The cloth**: both `stretches`, one looks right and the other left.
- **Stage 3**: nothing left on them. Between them `tub-shared`, shut; when they shout, and after each act, `tub-shared-bare`, green on all sides.
- *Sleeve gone*: a bare arm, a sewn place at the shoulder. *Apron gone too*: no pale leather on his front, a sewn place, a string.
- **The end**: `end`.

## Level

85, the dyers' green, large: teach a tree, and let others draw the conclusion.

## Letters and colors

- `r`, `b` a sleeve; `g` an apron, or the tub they share; `#` edges, skin, linen, leather, wood; `o` cloth, dyed hands, holes.
- **Each wears his trade, dull**: his `o` cells 30 % of red, or of blue, *but not those inside a weak part*. In `end` all `o` cells brown, (68, 58, 52).
- Without color: a bucket and a bald head; a paddle and a hood. `tub-red` has one wave in it, `tub-blue` three.
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a sewn place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![Both](shape.png) ![Red walks](shape-red-walks.png) ![He swings it](shape-red-warns.png) ![Thrown](shape-red-throws.png) ![His sleeve](shape-red-rests.png) ![His apron](shape-red-rests-green.png) ![Red shouts](shape-red-shouts.png) ![Blue walks](shape-blue-walks.png) ![The paddle](shape-blue-warns.png) ![His sleeve](shape-blue-rests.png) ![His apron](shape-blue-rests-green.png) ![Blue shouts](shape-blue-shouts.png) ![Stage 3](shape-blue-shouts-empty.png) ![Theirs](shape-tub-shared.png) ![Open](shape-tub-shared-bare.png) ![The end](shape-end.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 108 by 65 | (54, 35) | both, back to back over their tub: for the book and the door; not a pose of the fight |
| `shape-red-walks` | 75 by 71 | (38, 38) | the red one walks, step 1 |
| `shape-red-walks-green` | 75 by 71 | (38, 38) | a sleeve torn off |
| `shape-red-walks-empty` | 75 by 71 | (38, 38) | neither sleeve nor apron |
| `shape-red-walks-2` | 75 by 71 | (38, 38) | step 2 |
| `shape-red-walks-2-green` | 75 by 71 | (38, 38) | a sleeve torn off |
| `shape-red-walks-2-empty` | 75 by 71 | (38, 38) | neither sleeve nor apron |
| `shape-red-warns` | 75 by 71 | (38, 38) | he swings his bucket |
| `shape-red-warns-green` | 75 by 71 | (38, 38) | a sleeve torn off |
| `shape-red-warns-empty` | 75 by 71 | (38, 38) | neither sleeve nor apron |
| `shape-red-throws` | 75 by 71 | (38, 38) | he has thrown |
| `shape-red-throws-green` | 75 by 71 | (38, 38) | a sleeve torn off |
| `shape-red-throws-empty` | 75 by 71 | (38, 38) | neither sleeve nor apron |
| `shape-red-rests` | 75 by 71 | (38, 38) | after it: his sleeve. `r` (24, 41, 52, 65), 28 by 24: right 38 %, front right 81 %, front 100 %, front left 78 %, left 38 % |
| `shape-red-rests-green` | 75 by 71 | (38, 38) | after it: his apron. `g` (26, 40, 50, 63), 24 by 23: right 35 %, front right 77 %, front 92 %, front left 77 %, left 30 % |
| `shape-red-tidies` | 75 by 71 | (38, 38) | he straightens a leaf, and gives the other a look |
| `shape-red-tidies-green` | 75 by 71 | (38, 38) | a sleeve torn off |
| `shape-red-tidies-empty` | 75 by 71 | (38, 38) | neither sleeve nor apron |
| `shape-red-points` | 75 by 71 | (38, 38) | he has seen his tree |
| `shape-red-points-green` | 75 by 71 | (38, 38) | a sleeve torn off |
| `shape-red-points-empty` | 75 by 71 | (38, 38) | neither sleeve nor apron |
| `shape-red-stretches` | 75 by 71 | (38, 38) | an end of the cloth in his hands |
| `shape-red-stretches-green` | 75 by 71 | (38, 38) | a sleeve torn off |
| `shape-red-stretches-empty` | 75 by 71 | (38, 38) | neither sleeve nor apron |
| `shape-red-shouts` | 75 by 71 | (38, 38) | nose to nose: all bare. `r` (0, 28, 27, 51), 27 by 23: behind 59 %, front right 54 %, front 100 %, front left 100 %, left 100 %, behind left 89 %. `g` (49, 28, 67, 50), 18 by 22: behind 39 %, behind right 86 %, right 100 %, front right 100 %, front 100 %, front left 38 % |
| `shape-red-shouts-green` | 75 by 71 | (38, 38) | a sleeve torn off. `g` (49, 28, 67, 50), 18 by 22: behind 39 %, behind right 86 %, right 100 %, front right 100 %, front 100 %, front left 38 % |
| `shape-red-shouts-empty` | 75 by 71 | (38, 38) | neither sleeve nor apron |
| `shape-blue-walks` | 68 by 75 | (31, 38) | the blue one walks, step 1 |
| `shape-blue-walks-green` | 68 by 75 | (31, 38) | a sleeve torn off |
| `shape-blue-walks-empty` | 68 by 75 | (31, 38) | neither sleeve nor apron |
| `shape-blue-walks-2` | 68 by 75 | (31, 38) | step 2 |
| `shape-blue-walks-2-green` | 68 by 75 | (31, 38) | a sleeve torn off |
| `shape-blue-walks-2-empty` | 68 by 75 | (31, 38) | neither sleeve nor apron |
| `shape-blue-warns` | 68 by 75 | (31, 38) | his paddle over his shoulder |
| `shape-blue-warns-green` | 68 by 75 | (31, 38) | a sleeve torn off |
| `shape-blue-warns-empty` | 68 by 75 | (31, 38) | neither sleeve nor apron |
| `shape-blue-throws` | 68 by 75 | (31, 38) | the paddle comes down |
| `shape-blue-throws-green` | 68 by 75 | (31, 38) | a sleeve torn off |
| `shape-blue-throws-empty` | 68 by 75 | (31, 38) | neither sleeve nor apron |
| `shape-blue-rests` | 68 by 75 | (31, 38) | after it: his sleeve. `b` (22, 43, 43, 61), 21 by 18: right 28 %, front right 81 %, front 86 %, front left 70 % |
| `shape-blue-rests-green` | 68 by 75 | (31, 38) | after it: his apron. `g` (19, 42, 43, 63), 24 by 21: right 33 %, front right 83 %, front 92 %, front left 71 % |
| `shape-blue-tidies` | 68 by 75 | (31, 38) | he straightens a leaf, and gives the other a look |
| `shape-blue-tidies-green` | 68 by 75 | (31, 38) | a sleeve torn off |
| `shape-blue-tidies-empty` | 68 by 75 | (31, 38) | neither sleeve nor apron |
| `shape-blue-points` | 68 by 75 | (31, 38) | he has seen his tree |
| `shape-blue-points-green` | 68 by 75 | (31, 38) | a sleeve torn off |
| `shape-blue-points-empty` | 68 by 75 | (31, 38) | neither sleeve nor apron |
| `shape-blue-stretches` | 68 by 75 | (31, 38) | an end of the cloth in his hands |
| `shape-blue-stretches-green` | 68 by 75 | (31, 38) | a sleeve torn off |
| `shape-blue-stretches-empty` | 68 by 75 | (31, 38) | neither sleeve nor apron |
| `shape-blue-shouts` | 68 by 75 | (31, 38) | nose to nose: all bare. `g` (40, 28, 59, 50), 19 by 22: behind right 100 %, right 100 %, front right 100 %, front 68 %. `b` (4, 30, 21, 47), 17 by 17: behind 53 %, front 71 %, front left 100 %, left 100 %, behind left 80 % |
| `shape-blue-shouts-green` | 68 by 75 | (31, 38) | a sleeve torn off. `g` (40, 28, 59, 50), 19 by 22: behind right 100 %, right 100 %, front right 100 %, front 68 % |
| `shape-blue-shouts-empty` | 68 by 75 | (31, 38) | neither sleeve nor apron |
| `shape-tub-red` | 40 by 34 | (20, 17) | his tub; armor |
| `shape-tub-blue` | 40 by 34 | (20, 17) | the other's |
| `shape-tub-shared` | 42 by 34 | (21, 17) | the tub of both, shut |
| `shape-tub-shared-bare` | 42 by 34 | (21, 17) | the same, open: green. `g` (6, 2, 35, 32), 29 by 30: behind 86 %, behind right 68 %, right 67 %, front right 71 %, front 100 %, front left 74 %, left 67 %, behind left 71 % |
| `shape-bucket` | 20 by 22 | (10, 11) | the bucket, thrown |
| `shape-puddle` | 45 by 46 | (23, 23) | what it leaves, for a circle of 46; drawn only |
| `shape-dye` | 44 by 20 | (22, 10) | the wave of dye, to the front, for a lane of 44 |
| `shape-cloth-end` | 22 by 17 | (11, 4) | an end of the cloth, over its bar |
| `shape-cloth-piece` | 18 by 24 | (9, 12) | the cloth behind it, 24 long: repeat it |
| `shape-end` | 72 by 52 | (37, 25) | both on the edge of the tub, laughing; drawn only |

## Joints and centers

- The point of each is the middle of his chest, in every pose.
- **Nose to nose**: red reaches 19 in front of his point, blue 22: *their points 46 apart*, 5 of air between the noses. With the shared tub between them, 34 across, 80 apart.
- The bucket leaves red's hands 22 in front of his point; the dye 37 in front of blue's.
- The bar of the cloth is 18 behind the point (over his head): the first `cloth-end` there; its point is on the bar.

## To integrate it

- It has: two bodies, prowls, lanes, circles, traces, a lane between two bodies.
- It lacks: who blames whom; trees painted back.
- **Sizes**: red 49 by 54, blue 43 by 61 with his paddle (40 by 46 said the text); shouting 67 by 57 and 55 by 60, for the parts beside them. Tubs 40 by 34, handles included.
- *Files are named by dyer, then by pose*; their second stage ends in `-green`, their third in `-empty`: there the usual words would lie.
- **Never turn their backs to the wall when they shout**: both sides have to stay free. Between the two, the front share of a part counts for nothing: the other stands there.
- `rests`: front to the player. The sleeve of the blue one is 18 across, his paddle beside it stops waves from the left.
- The two are not one height: do not "correct" it.
