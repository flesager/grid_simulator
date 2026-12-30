# The Strangler Fig

![The Strangler Fig](concept.png)

## Idea

Three roots, in one breath.

## Inspiration

The plant. Checked: a bird or a bat leaves the seed high in a tree; the roots come down, fuse where they cross, and stand as a hollow lattice once the tree is dead, which happens often, *not always*. It is not sure that the fig is only a burden: trees that carry one may stand storms better (*Symbiosis*, 2017; I read of it, not the paper). Figs and their wasps: estimates go from 60 to 90 million years, some 75 to 80 in most: "eighty" is right. **To make exact in `bosses11.md`**: "each fig has its own wasp" is the rule, with many exceptions, up to four kinds for one fig; say *"nearly every fig has its own wasp"*. The wasp is not born "knowing no other": *she knows no other* will do. **Ours**: the pot, the smallest of the hothouse, jammed in the fork of a sawn tree, with two eyes: *it* holds, the tree looks out through the meshes. No sacred fig, no face cut in a root.

## Fight

As in `target/design/bosses11.md`. In short:

- **It holds** (`shape`): the net tight, nothing to hit. `reaches`, its roots up: they will come down. `hums`, two figs on the ground: the wasps. `groans`, after the big voice without a coat: more roots round the tree, `root-*-clenched` with it.
- **The net stretches** (`stretches`): the next fig alone, in front, *beside* the middle root, never behind it: blue left, green right, red left again.
- **A knot sung blue** is `root-*-open` for 0.4 s: a hand that lets go. *The blue key opens one, and one sees two others.*
- **All three**: `slack` and the three `root-*-slack`: the net lies in loops, the tree breathes, all that is left hangs in front, blue, red, green from left to right.
- *What is broken is a sewn place on the net*: one for the blue fig, two for the blue and the green.
- **The end**: `free`, the tree alone, narrow in the middle, in leaf.

## Level

84, the hothouse, large: the wide voice, three targets at once.

## Letters and colors

- `b` a knot, or the first fig; `g`, `r` the two others; `#` roots, edges; `o` the tree, the pot, its leaves, holes.
- **The fig wears the wrong coat**: the leaves of its pot dull blue, 30 % (the top 24 rows of the file, right of the point). In `free` the leaves are *green*, as strong as the garden's, 0.6: it is the only time.
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a sewn place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![It holds](shape.png) ![Roots up](shape-reaches.png) ![Its wasps](shape-hums.png) ![The tree groans](shape-groans.png) ![The blue fig](shape-stretches.png) ![The green one](shape-stretches-green.png) ![The last](shape-stretches-red.png) ![All let go](shape-slack.png) ![Stage 3](shape-slack-red.png) ![A knot](shape-root-left.png) ![Open](shape-root-left-open.png) ![Clenched](shape-root-middle-clenched.png) ![The tree](shape-free.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 101 by 94 | (50, 53) | it holds the tree; stage 1 |
| `shape-green` | 101 by 94 | (50, 53) | stage 2, the blue fig gone |
| `shape-red` | 101 by 94 | (50, 53) | stage 3, blue and green gone |
| `shape-reaches` | 101 by 94 | (50, 53) | roots up |
| `shape-reaches-green` | 101 by 94 | (50, 53) | stage 2 |
| `shape-reaches-red` | 101 by 94 | (50, 53) | stage 3 |
| `shape-hums` | 101 by 94 | (50, 53) | its wasps wake |
| `shape-hums-green` | 101 by 94 | (50, 53) | stage 2 |
| `shape-hums-red` | 101 by 94 | (50, 53) | stage 3 |
| `shape-groans` | 101 by 94 | (50, 53) | the tree was hurt |
| `shape-groans-green` | 101 by 94 | (50, 53) | stage 2 |
| `shape-groans-red` | 101 by 94 | (50, 53) | stage 3 |
| `shape-stretches` | 101 by 94 | (50, 53) | the net stretches: the blue fig. `b` (13, 72, 33, 90), 20 by 18: front right 89 %, front 100 %, front left 100 %, left 83 % |
| `shape-stretches-green` | 101 by 94 | (50, 53) | the green one. `g` (66, 70, 89, 90), 23 by 20: right 75 %, front right 100 %, front 96 %, front left 81 % |
| `shape-stretches-red` | 101 by 94 | (50, 53) | the red one, the last. `r` (7, 70, 39, 94), 32 by 24: front right 79 %, front 100 %, front left 100 %, left 79 %, behind left 21 % |
| `shape-slack` | 101 by 94 | (50, 53) | all three knots open: all figs bare. `b` (7, 68, 28, 87), 21 by 19: front right 65 %, front 90 %, front left 100 %, left 100 %, behind left 70 %. `g` (71, 68, 95, 90), 24 by 22: behind right 57 %, right 95 %, front right 100 %, front 92 %, front left 76 %. `r` (34, 70, 66, 94), 32 by 24: front right 93 %, front 100 %, front left 93 %, left 29 % |
| `shape-slack-green` | 101 by 94 | (50, 53) | stage 2. `g` (71, 68, 95, 90), 24 by 22: behind right 57 %, right 95 %, front right 100 %, front 92 %, front left 76 %. `r` (34, 70, 66, 94), 32 by 24: front right 93 %, front 100 %, front left 93 %, left 25 % |
| `shape-slack-red` | 101 by 94 | (50, 53) | stage 3. `r` (34, 70, 66, 94), 32 by 24: right 25 %, front right 93 %, front 100 %, front left 93 %, left 25 % |
| `shape-free` | 101 by 94 | (50, 53) | at the end, the tree alone; drawn only |
| `shape-root-left` | 47 by 70 | (14, 55) | the left great root; its knot. `b` (4, 45, 24, 66), 20 by 21: behind right 33 %, right 90 %, front right 100 %, front 100 %, front left 100 %, left 90 %, behind left 33 % |
| `shape-root-left-open` | 47 by 70 | (14, 55) | its knot has let go, 0.4 s |
| `shape-root-left-clenched` | 47 by 70 | (14, 55) | drawn tight; nothing to hit |
| `shape-root-left-slack` | 47 by 70 | (14, 55) | flat on the ground; *drawn only, no body* |
| `shape-root-middle` | 28 by 44 | (14, 29) | the middle great root; its knot. `b` (4, 19, 24, 40), 20 by 21: behind right 36 %, right 90 %, front right 100 %, front 100 %, front left 100 %, left 90 %, behind left 36 % |
| `shape-root-middle-open` | 28 by 44 | (14, 29) | its knot has let go, 0.4 s |
| `shape-root-middle-clenched` | 28 by 44 | (14, 29) | drawn tight; nothing to hit |
| `shape-root-middle-slack` | 28 by 44 | (14, 29) | flat on the ground; *drawn only, no body* |
| `shape-root-right` | 47 by 70 | (33, 55) | the right great root; its knot. `b` (23, 45, 43, 66), 20 by 21: behind right 36 %, right 90 %, front right 100 %, front 100 %, front left 100 %, left 90 %, behind left 36 % |
| `shape-root-right-open` | 47 by 70 | (33, 55) | its knot has let go, 0.4 s |
| `shape-root-right-clenched` | 47 by 70 | (33, 55) | drawn tight; nothing to hit |
| `shape-root-right-slack` | 47 by 70 | (33, 55) | flat on the ground; *drawn only, no body* |
| `shape-root-lands` | 30 by 30 | (15, 15) | a root that came down, for a circle of 30 |
| `shape-root-tip` | 36 by 39 | (18, 18) | the root along the ground, its end, to the front |
| `shape-root-piece` | 32 by 26 | (16, 13) | behind it, 26 long: repeat it |
| `shape-wasp` | 16 by 16 | (8, 7) | a wasp, to the front |
| `shape-overgrown` | 24 by 24 | (12, 12) | 4 by 4 blocks of the arbour, overgrown: laid over the leaves; drawn only |

## Joints and centers

- Its point is the middle of the trunk. **The knots' points**: (-72, 54), (0, 54), (72, 54) from it. Draw the great roots first, the body over them: their upper ends go under it.
- `root-right` is `root-left` mirrored.
- `overgrown` covers 24 by 24: it lies on one end of the arbour, the whole depth of it; turn it by quarters so that two of them differ.

## To integrate it

- It has: planted, strikes, lanes, spiral, targets that forget.
- It lacks: three held together; the tree that must not be hurt; an arbour that shrinks.
- **Sizes**: 98 by 89 (96 by 80 said the text), pot and leaves in it.
- **The room is short.** The point 24 off the wall plus 53 of body behind it puts the knots 131 from the wall; the arbour 100 before them and a ship 160 before them do not fit in 288. *Stand the point 62 from the wall*, 9 cells behind the pot, not a way through: knots at 116, ship at 276. Or bring the arbour to 84.
- **In `slack` take the bodies of the great roots away**: the middle one stands before the red fig (from the front its knot would hide most of it).
- `stretches-red` puts the last fig on the left, where the blue one hung: for the same reason.
- The knots are open from the front, and aslant; from behind not at all.
- `shape-*` of the body are alike but for the sewn places: stage 1 has none.
