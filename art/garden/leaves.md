# The leaves of the Borrowed Garden

![The leaves](leaves.png)

One pixel block is one cell; colors as at 0.6 of full strength over the ground. The same in the color-blind palette (`leaves-color-blind.png`), in plain gray (`leaves-gray.png`), all three at the game's real size, 2.67 pixels a cell (`leaves-real-size.png`). The five first bosses over them, at real size: `bosses-real-size.png`, `bosses-color-blind.png`, `bosses-gray.png`. Everything is made by `draw/garden81.py`, the pictures by `draw/view81.py` and `draw/scene81.py`.

## Four leaves

| Color | Leaf | In a slot of 12 by 12 cells (2 by 2 blocks) | Told by |
|---|---|---|---|
| blue | **needles** | one sprig, all needles, lines 1 cell wide | thin and many, nothing round |
| green | **ovals** | three leaves (two aslant), a darker rib | round, closed |
| yellow | **fans** | one, three blades, two slits, a point below | open at the top |
| red | **hands** | one, five points, a stem | points all round |

Many and thin, then few and round, then one open, then one whole: the order of the waves, short to long.

## Files

A comment, the point, then one character a cell, as `Sprite::read` takes them.

| Letter | Color |
|---|---|
| `*` | the leaf's color, whole |
| `+` | 0.68 of it: rib, stem |
| `-` | 0.26 of it: the shade under the leaves |
| `#` | pale, (228, 228, 234): card, cage, corners of the tub |
| `=` | wood or stone, (176, 160, 140) |
| `o` | dark, (24, 24, 32): ink |

`*`, `+`, `-` at **0.6** over the ground; tag, tub and cage at 0.86.

| File | Size | What |
|---|---|---|
| `leaf-KIND`, `leaf-KIND-aslant` | 12 by 12 | one slot, upright and turned by 45 degrees; quarter turns give the other ways |
| `leaf-KIND-thin` | 12 by 6 | for a hedge 1 block thick; a quarter turn for one that goes down |
| `leaf-KIND-small` | 8 by 8 | a leaf that falls; the one a bower gets; the crown of the orange tree |
| `tree-loose-COLOR` | 54 by 54 | 8 by 8 blocks: its leaves hang 3 cells over on each side. Its point is the middle |
| `tree-half-blue-to-red`, `...-mask` | 54 by 54 | half taught; the mask says which cells are of the new color (`n`) |
| `slots.txt` | 24 lines | a loose tree, leaf by leaf: left, top, quarter turns, aslant or not, in the order they are laid |
| `tree-clipped-COLOR` | 50 by 50 | 8 by 8 blocks, and a line 1 cell wide *round* it |
| `hedge-2-COLOR`, `hedge-1-COLOR` | 50 by 14, 50 by 8 | 8 blocks by 2 and by 1; any length by slots of 2 blocks |
| `tag-COLOR` | 17 by 9 | the card, its sign: 3 waves, 2, 1.5, 1 |
| `tub-COLOR` | 12 by 12 | the orange tree in its tub: one leaf in a box with four pale corners |
| `cricket`, `cricket-sings` | 12 by 12 | in its cage; its wings up while the ring leaves |
| `wall` | 96 by 36 | the rock: coping, then brick |
| `wall-tree` | 58 by 30 | a fruit tree trained flat on it, its foot at the coping |

KIND: `needles`, `ovals`, `fans`, `hands`. COLOR: `blue`, `green`, `yellow`, `red`.

## How each thing is told

- **Loose**: a ragged round, leaves turned every way, no line about it. Let two or three `-small` leaves lie or fall within 12 cells of it.
- **Clipped**: a square, a hard line round it, the leaves *in rows, all upright*. The line and the rows both say it; no leaf falls.
- **A hedge of two colors**: two of them back to back, the two lines on the same cells; draw the one line of either, not both.
- **Any other cut shape** (a ring, a ball, a bird): fill it with upright slots from its own corner, cut them at its edge, put the line round it.
- **It learns**: lay the 24 slots in the order of `slots.txt`, those nearest to whoever sings in the new kind first, *one by one up to twelve*, then all at once. Each leaf is laid with a line of shade (`-`) round it wherever it lies on others: that is what keeps one from the next. Two kinds on one tree are seen without color.
- **The tag** lies on the middle of a tree, on the middle of a hedge (over a thin one it sticks out by half a cell on each side), upright whatever the hedge does. Under a boss who sits in the tree, move it to the edge.
- **A tree that gives no color** (pecked bare, 89): the line of the clipped one and its shade, no `*` inside, no tag.
- **The orange tree** is a loose one: change its crown at once, there is no room to do it by halves.
- **The cricket** is pale: a cricket is no target. Its color is told by its ring, and by a blue tag beside the cage.

## The rock

- `wall`: row 0 is on the side of the ground. The coping, 3 cells of (176, 160, 140), a joint every 16; under it a dark line, then bricks 8 by 4 with their joints, (64, 43, 40), some (52, 36, 35), joints (26, 24, 30). The pattern repeats every 16 cells along and every 8 below row 4; which bricks are darker is chance. *Bricks lie flat on the screen everywhere*; only the coping follows the edge, so a wall that goes down needs no turned bricks.
- Color-blind palette: the coping 1.7 wide, (192, 192, 202), as `EDGE_COLOR_BLIND` asks, if the test wants it.
- `wall-tree`: wood (104, 92, 80), leaves (56, 72, 60), fruit (112, 84, 66): all under a third of a target. Turn it so that its foot is at the coping; one every 100 cells or so, only where the wall is 5 blocks deep or more.

## To watch

- **In plain gray red leaves are the darkest, yellow the lightest; blue and red are nearly as light as each other**: only the shape tells them there, and it does.
- A loose tree is 650 to 950 runs of cells, a clipped one up to 1,100. Eight trees as polygons every frame are many: paint them once into a texture, and again when a leaf turns.
- At 0.6, `*` of red is (147, 34, 30): a target of the same red, at full strength and with its sign, still stands out on it. Do not go over 0.65.
- What I have not seen: waves passing over them, and the leaves in motion.
