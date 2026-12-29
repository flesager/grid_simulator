# The Tree that Fell

![The Tree that Fell](concept.png)

## Idea

Nobody heard it. Fire at its leaves.

## Inspiration

The riddle: if a tree falls in a wood and nobody is there, does it make a sound? Checked, and **to correct in `bosses10.md`**: *Berkeley never asked it*. In 1710 he only wrote that things are there when somebody perceives them. The question as printed first asked about an *island*: *The Chautauquan*, June 1883, which answered no; *Scientific American* asked it again in 1884; the lonely wood is in a school book, Mann and Twiss, *Physics*, 1910. So: "asked since the 1880s, and often said to be Berkeley's". **Ours**: the stump with a face in its cut, that waits, and laughs when somebody has heard; the pine that hangs on it and gets up again.

## Fight

As in `target/design/bosses10.md`. In short:

- **The pine is a limb of its own**, laid over the stump at the same point. Unheard, it is `shape-pine-unheard`, dashes, no body; heard, `shape-pine`, a wall.
- **Heard**, the stump is on its edge (`shape-tipped`), the cut to the front, where the pine lies: *all that is left is bare behind*, on the side away from the pine. One goes round.
- **Not heard**, the pine gets up and its roots strain (`shape-strains`): the next part alone, *in front*, between two roots.
- *What is broken is a hole with a cross.* The face says the rest: it waits, it strains, it laughs.

## Level

71, the first of the wood: one body that does not move, one thing to understand.

## Letters and colors

- `b`, `g`, `r` what is under it; `#` edges, torn wood, the lines of the boughs; `o` bark, needles, the holes.
- **Without color**, as in the last chapters: blue, thin lines; green, three bars; red, two wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![Upright](shape.png) ![It strains](shape-strains.png) ![Its heart, straining](shape-strains-red.png) ![Tipped over](shape-tipped.png) ![Stage 2](shape-tipped-green.png) ![Heard](shape-pine.png) ![Unheard](shape-pine-unheard.png) ![It leans](shape-pine-leans.png) ![Upright, from above](shape-pine-up.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 98 by 55 | (49, 26) | the stump, upright, roots all round; nothing to hit |
| `shape-strains` | 98 by 55 | (49, 26) | the pine gets up again; blue in front. `b` (39, 34, 59, 50), 20 by 16: front right 33 %, front 70 %, front left 35 % |
| `shape-strains-green` | 98 by 55 | (49, 26) | the same, green. `g` (37, 33, 61, 53), 24 by 20: front right 48 %, front 67 %, front left 48 % |
| `shape-strains-red` | 98 by 55 | (49, 26) | the same, its heart. `r` (33, 32, 65, 55), 32 by 23: front right 50 %, front 81 %, front left 53 % |
| `shape-tipped` | 98 by 55 | (49, 26) | heard: tipped over, all bare behind. `r` (34, 5, 64, 26), 30 by 21: behind 93 %, behind right 59 %, behind left 57 %. `g` (69, 11, 92, 32), 23 by 21: behind 65 %, behind right 50 %. `b` (11, 12, 30, 32), 19 by 20: behind 74 %, behind left 50 % |
| `shape-tipped-green` | 98 by 55 | (49, 26) | stage 2: a hole where the blue was. `r` (34, 5, 64, 26), 30 by 21: behind 93 %, behind right 59 %, behind left 57 %. `g` (69, 11, 92, 32), 23 by 21: behind 65 %, behind right 50 % |
| `shape-tipped-red` | 98 by 55 | (49, 26) | stage 3: two holes, its heart. `r` (34, 5, 64, 26), 30 by 21: behind 93 %, behind right 59 %, behind left 57 % |
| `shape-pine` | 44 by 93 | (22, -12) | the pine, lying, heard: a body, trunk 20 wide, crown 44 |
| `shape-pine-unheard` | 44 by 93 | (22, -12) | **not there**: its outline in dashes, 1 cell wide; drawn only |
| `shape-pine-leans` | 42 by 48 | (21, -7) | it leans, half way down; drawn only |
| `shape-pine-up` | 44 by 43 | (22, 21) | upright, seen from above: a wheel of boughs; drawn only, over the stump |
| `shape-cone` | 10 by 14 | (5, 7) | a cone, its point to the front |

## Joints and centers

- **One joint for all**: the middle of the stump. The point of the pine's files is *outside* their box, 12 cells above it (7 for `leans`): the pine begins 12 cells in front of the joint, its crown is 58 to 105 from it, its middle 82, its top 105.
- Draw order: the pine, then the stump over its foot.
- To fall: `pine-up`, then `pine-leans`, then `pine-unheard`. To get up, the other way, turned 0 to 10 degrees back.

## To integrate it

- It has: planted, a limb that turns round a joint, lane, ring, strikes, opens.
- It lacks: the limb there or not; called by a shot's line.
- **While it strains**, hold `pine-up` 16 cells *behind* the point: over the middle it would cover the part.
- Tipped, it is 98 wide with its roots (56 said the text), 53 deep; upright 58 by 51. Lying, it needs 105 in front of the point.
- *Tipped, nothing is open from the front*: whoever fired at the crown has some 130 cells to fly round, 0.8 s of the 4.5 (W). If that is too much, add it to the time rather than turning the stump.
- The leaves that blow without a sound are yours to draw: pale, (176, 164, 143), 5 by 2.
