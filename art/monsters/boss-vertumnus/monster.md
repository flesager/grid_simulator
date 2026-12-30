# Vertumnus

![Vertumnus](concept.png)

## Idea

Turn the year against him.

## Inspiration

Ovid, *Metamorphoses* XIV, 623 and after. Checked in Riley's old translation: he came to Pomona's garden as a *reaper* with a basket of corn, a *mower* with hay round his head, an *ox driver* with his whip, a *pruner of the vine with a knife*, a man with a ladder come for the fruit, a *soldier*, a *fisherman*, last as an *old woman*; then as himself. **The list in `bosses11.md` is right**, and his pruning knife is Ovid's. Propertius (IV, 2) lets his statue speak: it stood in a street of Rome, and *people dressed it by the season*: that is our masks, and older than any painting. His feast was on 13 August; the last trace of his cult is an inscription of about the year 300: "nobody for fifteen hundred years" is right, and more. Arcimboldo's *Vertumnus*, 1590 or 1591 (Skokloster, Sweden), is in the public domain (he died in 1593): **we take only the idea of a face of things that grow**. *Not his arrangement*: his is one bust, all seasons at once, of heaped fruit, a pear for a nose, apples for cheeks, pods for eyelids. **Ours**: three separate masks on a head of plaited willow; winter of bark, twigs and ice; spring of tendrils, with peas for a beard; autumn of vine leaves, with husks for brows and an acorn for a nose.

## Fight

As in `target/design/bosses11.md`. In short:

- **He wears a season** (`winter`, `spring`, `autumn`); *the two others hang beside him on a rail*. An empty hook with a sewn place: that one is broken.
- **He turns the year**: `-turns`, eyes shut; then the trees; then, half a second later, the next face.
- **He acts**: `-acts`: a round mouth; in autumn, two full cheeks.
- **After it** `-slips`: his mask to one side, willow under it, *the part of that season bare in front*: sloes left, peas right, the apple in the middle. *Always at the same place.*
- **The year turned without him** (`caught`): half of one face, half of another, his own eyes in the gap; all that is left is bare. *The right half is always autumn: it goes last.*
- **Summer** (`summer`): corn round his head, no mask, a smile: he has put them down beside him. All bare.
- **Stage 3, himself**: `himself-walks`, a hand on his buttonhole; `himself-trims`, two strokes; then `himself-straightens`, bare. The year turned once more: `himself-wrong`, bare.
- **The end**: `himself-looks`, `himself-bows`, `himself-asleep`.

## Level

90, the great beds, large: the last of the garden, all of its rule.

## Letters and colors

- `b` sloes, `g` peas, or his buttonhole; `r` an apple; `#` edges, ice, corn, willow, straw; `o` bark, leaves, coat, holes.
- **His mask wears its season, dull**: `o` cells 30 % of blue, green or red, *but not those inside a weak part*. In `caught`, left of the point the color of the mask on the left, right of it red.
- **Himself**: his `o` cells 30 % of the color of the tree he is under; in `himself-wrong`, of the one that tree has just taken.
- Without color: twigs and ice, curls and pods, points of vine, ears of corn: *four outlines*.
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a sewn place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![Winter](shape-winter.png) ![He breathes](shape-winter-acts.png) ![Sloes](shape-winter-slips.png) ![Spring](shape-spring.png) ![Peas](shape-spring-slips.png) ![Autumn](shape-autumn.png) ![The gale](shape-autumn-acts.png) ![The apple](shape-autumn-slips.png) ![The last](shape-autumn-alone.png) ![He turns the year](shape-autumn-turns.png) ![Caught](shape-caught.png) ![The last, caught](shape-caught-alone.png) ![Summer](shape-summer.png) ![Himself](shape-himself-walks.png) ![Trims](shape-himself-trims.png) ![His buttonhole](shape-himself-straightens.png) ![The wrong coat](shape-himself-wrong.png) ![Asleep](shape-himself-asleep.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 130 by 106 | (66, 54) | winter, whole: the same as `shape-winter`, for the book and the door |
| `shape-winter` | 130 by 106 | (66, 54) | winter: he wears it |
| `shape-winter-acts` | 130 by 106 | (66, 54) | winter: he breathes frost |
| `shape-winter-turns` | 130 by 106 | (66, 54) | winter: eyes shut, a ring leaves him |
| `shape-winter-slips` | 130 by 106 | (66, 54) | winter: his mask has slipped. `b` (26, 79, 48, 98), 22 by 19: right 47 %, front right 100 %, front 100 %, front left 100 %, left 53 % |
| `shape-winter-no-spring` | 130 by 106 | (66, 54) | winter: he wears it; spring is broken |
| `shape-winter-acts-no-spring` | 130 by 106 | (66, 54) | winter: he breathes frost; spring is broken |
| `shape-winter-turns-no-spring` | 130 by 106 | (66, 54) | winter: eyes shut, a ring leaves him; spring is broken |
| `shape-winter-slips-no-spring` | 130 by 106 | (66, 54) | winter: his mask has slipped; spring is broken. `b` (26, 79, 48, 98), 22 by 19: right 47 %, front right 100 %, front 100 %, front left 100 %, left 74 % |
| `shape-spring` | 130 by 106 | (66, 54) | spring: he wears it |
| `shape-spring-acts` | 130 by 106 | (66, 54) | spring: he calls the shoots |
| `shape-spring-turns` | 130 by 106 | (66, 54) | spring: eyes shut, a ring leaves him |
| `shape-spring-slips` | 130 by 106 | (66, 54) | spring: his mask has slipped. `g` (83, 76, 107, 98), 24 by 22: right 82 %, front right 100 %, front 100 %, front left 91 % |
| `shape-spring-no-winter` | 130 by 106 | (66, 54) | spring: he wears it; winter is broken |
| `shape-spring-acts-no-winter` | 130 by 106 | (66, 54) | spring: he calls the shoots; winter is broken |
| `shape-spring-turns-no-winter` | 130 by 106 | (66, 54) | spring: eyes shut, a ring leaves him; winter is broken |
| `shape-spring-slips-no-winter` | 130 by 106 | (66, 54) | spring: his mask has slipped; winter is broken. `g` (83, 76, 107, 98), 24 by 22: right 82 %, front right 100 %, front 100 %, front left 91 % |
| `shape-autumn` | 130 by 106 | (66, 54) | autumn: he wears it |
| `shape-autumn-acts` | 130 by 106 | (66, 54) | autumn: he fills his cheeks |
| `shape-autumn-turns` | 130 by 106 | (66, 54) | autumn: eyes shut, a ring leaves him |
| `shape-autumn-slips` | 130 by 106 | (66, 54) | autumn: his mask has slipped. `r` (50, 81, 82, 106), 32 by 25: right 72 %, front right 100 %, front 100 %, front left 100 %, left 76 % |
| `shape-autumn-no-winter` | 130 by 106 | (66, 54) | autumn: he wears it; winter is broken |
| `shape-autumn-acts-no-winter` | 130 by 106 | (66, 54) | autumn: he fills his cheeks; winter is broken |
| `shape-autumn-turns-no-winter` | 130 by 106 | (66, 54) | autumn: eyes shut, a ring leaves him; winter is broken |
| `shape-autumn-slips-no-winter` | 130 by 106 | (66, 54) | autumn: his mask has slipped; winter is broken. `r` (50, 81, 82, 106), 32 by 25: right 72 %, front right 100 %, front 100 %, front left 100 %, left 84 % |
| `shape-autumn-no-spring` | 130 by 106 | (66, 54) | autumn: he wears it; spring is broken |
| `shape-autumn-acts-no-spring` | 130 by 106 | (66, 54) | autumn: he fills his cheeks; spring is broken |
| `shape-autumn-turns-no-spring` | 130 by 106 | (66, 54) | autumn: eyes shut, a ring leaves him; spring is broken |
| `shape-autumn-slips-no-spring` | 130 by 106 | (66, 54) | autumn: his mask has slipped; spring is broken. `r` (50, 81, 82, 106), 32 by 25: right 76 %, front right 100 %, front 100 %, front left 100 %, left 76 % |
| `shape-autumn-alone` | 130 by 106 | (66, 54) | autumn: he wears it; stage 2, the last |
| `shape-autumn-acts-alone` | 130 by 106 | (66, 54) | autumn: he fills his cheeks; stage 2, the last |
| `shape-autumn-turns-alone` | 130 by 106 | (66, 54) | autumn: eyes shut, a ring leaves him; stage 2, the last |
| `shape-autumn-slips-alone` | 130 by 106 | (66, 54) | autumn: his mask has slipped; stage 2, the last. `r` (50, 81, 82, 106), 32 by 25: right 76 %, front right 100 %, front 100 %, front left 100 %, left 84 % |
| `shape-caught` | 130 by 106 | (66, 54) | caught between two faces: all bare. `g` (82, 76, 107, 98), 25 by 22: behind right 71 %, right 91 %, front right 100 %, front 100 %, front left 54 %. `b` (26, 79, 48, 98), 22 by 19: front right 52 %, front 100 %, front left 100 %, left 100 %, behind left 86 %. `r` (50, 82, 83, 106), 33 by 24: right 33 %, front right 90 %, front 100 %, front left 100 %, left 33 % |
| `shape-summer` | 130 by 106 | (66, 54) | summer: all bare. `g` (82, 76, 107, 98), 25 by 22: right 77 %, front right 100 %, front 100 %, front left 57 %. `b` (26, 79, 48, 98), 22 by 19: front right 52 %, front 100 %, front left 100 %, left 100 %. `r` (50, 82, 83, 106), 33 by 24: right 33 %, front right 90 %, front 100 %, front left 100 %, left 33 % |
| `shape-caught-no-winter` | 130 by 106 | (66, 54) | caught between two faces: all bare; winter is broken. `g` (82, 76, 107, 98), 25 by 22: behind right 71 %, right 91 %, front right 100 %, front 100 %, front left 54 %. `r` (50, 82, 83, 106), 33 by 24: right 33 %, front right 90 %, front 100 %, front left 97 %, left 71 % |
| `shape-summer-no-winter` | 130 by 106 | (66, 54) | summer: all bare; winter is broken. `g` (82, 76, 107, 98), 25 by 22: right 77 %, front right 100 %, front 100 %, front left 57 %. `r` (50, 82, 83, 106), 33 by 24: right 33 %, front right 90 %, front 100 %, front left 100 %, left 88 %, behind left 29 % |
| `shape-caught-no-spring` | 130 by 106 | (66, 54) | caught between two faces: all bare; spring is broken. `b` (26, 79, 48, 98), 22 by 19: front right 52 %, front 100 %, front left 100 %, left 100 %, behind left 86 %. `r` (50, 82, 82, 106), 32 by 24: right 79 %, front right 97 %, front 100 %, front left 100 %, left 33 % |
| `shape-summer-no-spring` | 130 by 106 | (66, 54) | summer: all bare; spring is broken. `b` (26, 79, 48, 98), 22 by 19: front right 52 %, front 100 %, front left 100 %, left 100 %. `r` (50, 82, 82, 106), 32 by 24: behind right 32 %, right 88 %, front right 100 %, front 100 %, front left 100 %, left 33 % |
| `shape-caught-alone` | 130 by 106 | (66, 54) | caught between two faces: all bare; stage 2, the last. `r` (50, 82, 82, 106), 32 by 24: right 79 %, front right 97 %, front 100 %, front left 100 %, left 88 %, behind left 29 % |
| `shape-summer-alone` | 130 by 106 | (66, 54) | summer: all bare; stage 2, the last. `r` (50, 82, 82, 106), 32 by 24: behind right 32 %, right 88 %, front right 100 %, front 100 %, front left 100 %, left 88 %, behind left 29 % |
| `shape-himself-walks` | 81 by 56 | (38, 30) | himself, step 1 |
| `shape-himself-walks-2` | 81 by 56 | (38, 30) | step 2 |
| `shape-himself-trims` | 81 by 56 | (38, 30) | his knife goes round him, stroke 1 |
| `shape-himself-trims-2` | 81 by 56 | (38, 30) | stroke 2 |
| `shape-himself-straightens` | 81 by 56 | (38, 30) | he straightens his buttonhole. `g` (25, 28, 51, 53), 26 by 25: right 28 %, front right 78 %, front 92 %, front left 78 %, left 28 % |
| `shape-himself-wrong` | 81 by 56 | (38, 30) | in the wrong coat, before everybody. `g` (25, 29, 51, 53), 26 by 24: right 29 %, front right 82 %, front 92 %, front left 78 %, left 33 % |
| `shape-himself-looks` | 81 by 56 | (38, 30) | the end: he looks at his leaf |
| `shape-himself-bows` | 81 by 56 | (38, 30) | the end: a small bow |
| `shape-himself-asleep` | 81 by 56 | (38, 30) | the end: asleep |
| `shape-icicles` | 24 by 25 | (12, 13) | icicles that came down, for a circle of 32 |
| `shape-shoots` | 26 by 24 | (13, 12) | shoots out of a crack, for a lane of 30, 24 long: repeat it |
| `shape-leaf` | 16 by 15 | (8, 6) | a leaf of the gale |
| `shape-plum` | 12 by 11 | (6, 5) | a plum |

## Joints and centers

- The point of the face is between his eyes, 54 from the back of the box: *56 from the wall*, he is planted.
- Middles of the parts: sloes (-29, 33), peas (29, 33), the apple (0, 40) from it.
- Himself: the middle of his chest. He gets up where the face was.
- **His trees, 9 by 9 blocks, are the garden's loose ones**: `garden/tree-loose-*` is 54 by 54, which is 9 blocks to the cell. No new drawing: only their body is 54 and not 48.

## To integrate it

- It has: planted, poses, circles, lanes, wind, rings; walks; `flees`.
- It lacks: the year; acts by season; masks one over the other.
- **Sizes**: a face 90 to 98 wide and 98 to 105 deep, 120 with the masks on their rail (124 by 104 said the text). `summer` is the widest, 130, the limit. Himself 41 by 53, 49 with his knife (42 by 44).
- *The rail and what hangs on it reflect*, and shade the sloes and the peas from the side; from the front nothing does.
- `slips` shows the season that was worn, and not another: pick the file by the season first, then by what is broken. `-no-spring` does not exist for spring, and so on.
- `caught`: a mask broken is not shown; `-alone` is willow and half of autumn.
- *He never shows two parts in `slips`*: the wish to fire at the masks on the rail is answered by an echo.
- `himself-*`: front to the player for `straightens` and `wrong`.
