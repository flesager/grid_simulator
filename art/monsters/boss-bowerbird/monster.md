# The Bowerbird

![The Bowerbird](concept.png)

## Idea

Give him something blue, elsewhere.

## Inspiration

The animal: the satin bowerbird of eastern Australia. Checked: the males build two walls of twigs with an alley between and a small court before it, and lay out what they find that is blue: feathers, flowers, berries, in towns bottle caps, pegs and straws; *snail shells too, and greenish yellow things where blue ones are rare*. He dances with one of his treasures in his bill, the female watching from the alley; he paints the walls with chewed plants. His eyes are blue, his bill pale and short. A male turns glossy blue black only in about his seventh year, and the birds steal from one another's courts. **To correct in `bosses11.md`**: he does *not* throw out snail shells with disgust, he keeps them; have him throw *corks, and whatever is red*, or let the shell be the wrong one. **Ours**: he sees a whole blue tree. After no character.

## Fight

As in `target/design/bosses11.md`. In short:

- **He struts** (`shape`, `struts-2`) before `shape-bower`. *A tree begins to turn*: `shape-neck`.
- **He throws** (`shape-throws`), **he runs** (`shape-runs`, head low, wings half open), **he whirrs** (`shape-whirrs`, wings up).
- **He bows** at the end of his run, *to the wall, his back to the room* (`shape-bows`): the next part alone, **bare behind**.
- **A blue tree** (`shape-dances`): the tree is in front of him, his back to all the world: all that is left is **bare behind**, and at the sides. The breast is seen past his back: a little at first, more as tail and wing go, whole at the end.
- *Tail gone*: two quills. *Wing gone*: a sewn wing, right of the drawing.
- Stage 3, a leaf for you: `shape-neck-red`, and the needles of the garden (`garden/leaf-needles-small`) at the end of his bill.

## Level

83: make something blue, over there.

## Letters and colors

- `b` tail, `g` wing, `r` breast; `#` edges, bill, quills, claws, twigs; `o` his coat, deep blue black, never bluer than (35, 40, 66).
- What lies in his court is `o` too: *a dull blue*, (30, 50, 98) at most, a third of a target's, no sign on it.
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a sewn or mended place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![He struts](shape.png) ![Stage 2](shape-green.png) ![Stage 3](shape-red.png) ![A tree turns](shape-neck.png) ![He throws](shape-throws.png) ![He runs](shape-runs.png) ![He whirrs](shape-whirrs.png) ![His tail](shape-bows.png) ![His wing](shape-bows-green.png) ![His breast](shape-bows-red.png) ![He dances](shape-dances.png) ![Stage 2](shape-dances-green.png) ![Stage 3](shape-dances-red.png) ![His bower](shape-bower.png) ![A feather](shape-feather.png) ![The cornflower](shape-cornflower.png) ![A cap](shape-cap.png) ![A shell](shape-snail.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 53 by 75 | (25, 33) | he struts, step 1; stage 1 |
| `shape-green` | 53 by 75 | (25, 33) | stage 2, no tail |
| `shape-red` | 53 by 75 | (25, 33) | stage 3, no tail, a sewn wing |
| `shape-struts-2` | 53 by 75 | (25, 33) | step 2 |
| `shape-struts-2-green` | 53 by 75 | (25, 33) | stage 2 |
| `shape-struts-2-red` | 53 by 75 | (25, 33) | stage 3 |
| `shape-neck` | 53 by 75 | (25, 33) | his neck long |
| `shape-neck-green` | 53 by 75 | (25, 33) | stage 2 |
| `shape-neck-red` | 53 by 75 | (25, 33) | stage 3 |
| `shape-throws` | 53 by 75 | (25, 33) | a snail shell in his bill |
| `shape-throws-green` | 53 by 75 | (25, 33) | stage 2 |
| `shape-throws-red` | 53 by 75 | (25, 33) | stage 3 |
| `shape-runs` | 53 by 75 | (25, 33) | he runs at the rival |
| `shape-runs-green` | 53 by 75 | (25, 33) | stage 2 |
| `shape-runs-red` | 53 by 75 | (25, 33) | stage 3 |
| `shape-whirrs` | 53 by 75 | (25, 33) | wings up |
| `shape-whirrs-green` | 53 by 75 | (25, 33) | stage 2 |
| `shape-whirrs-red` | 53 by 75 | (25, 33) | stage 3 |
| `shape-bows` | 53 by 75 | (25, 33) | he bows to the wall: his tail. `b` (15, 6, 35, 26), 20 by 20: behind 100 %, behind right 100 %, right 85 %, front right 21 %, left 80 %, behind left 100 % |
| `shape-bows-green` | 53 by 75 | (25, 33) | his wing. `g` (13, 16, 37, 39), 24 by 23: behind 58 %, behind right 50 %, right 30 %, left 26 %, behind left 62 % |
| `shape-bows-red` | 53 by 75 | (25, 33) | his breast, from under him. `r` (10, 12, 40, 34), 30 by 22: behind 100 %, behind right 90 %, right 50 %, left 50 %, behind left 90 % |
| `shape-dances` | 53 by 75 | (25, 33) | he dances: all bare behind. `b` (2, 7, 21, 26), 19 by 19: behind 100 %, behind right 94 %, right 26 %, front left 89 %, left 100 %, behind left 100 %. `g` (29, 12, 53, 31), 24 by 19: behind 92 %, behind right 100 %, right 100 %, front right 79 %, front 21 %, behind left 75 %. `r` (8, 25, 42, 45), 34 by 20: right 30 %, left 60 %, behind left 37 % |
| `shape-dances-green` | 53 by 75 | (25, 33) | stage 2. `g` (29, 12, 53, 31), 24 by 19: behind 83 %, behind right 100 %, right 100 %, front right 79 %, front 21 %, behind left 58 %. `r` (8, 25, 42, 45), 34 by 20: behind 29 %, right 30 %, left 60 %, behind left 53 % |
| `shape-dances-red` | 53 by 75 | (25, 33) | stage 3. `r` (9, 21, 41, 43), 32 by 22: behind 75 %, behind right 72 %, right 73 %, left 73 %, behind left 81 % |
| `shape-bower` | 60 by 34 | (30, 17) | his bower, its court to the front; twigs, armor or drawn only |
| `shape-snail` | 9 by 10 | (4, 5) | a snail shell, that flies |
| `shape-cork` | 8 by 10 | (4, 5) | a cork, that flies |
| `shape-feather` | 8 by 16 | (4, 8) | of his court: a feather, drawn only |
| `shape-berry` | 8 by 8 | (4, 4) | a berry |
| `shape-cap` | 10 by 10 | (5, 5) | a bottle cap |
| `shape-cornflower` | 12 by 12 | (6, 6) | the cornflower |

## Joints and centers

- His point is the middle of his back; the end of his bill 31 in front of it, 41 in `neck` (a little left of the drawing: (-1, 41) from the point).
- **Dancing, he stands with his point 58 cells from the middle of the tree**: his bill touches its leaves.
- The bower: its point the middle of the alley; the court is 14 to 26 cells in front of it. About twelve things lie there, as in the picture; *each leaf he has torn off is one more*.

## To integrate it

- It has: prowls, dashes, fans, rings, dances (the Dahu that thinks; `goes_on`).
- It lacks: led off by a tree that turned blue.
- **Sizes**: he struts 37 by 64 with tail and bill, 50 across with wings half open (56 by 46 said the text); one box of 53 by 75 for all.
- **He is bare behind, not in front**, in `bows` and in `dances`: turn his front to the wall, or to the tree, *not to the player*.
- Red through him goes on into the tree, as the text wants.
- The bower's ground is dark brown: if its `o` cells are drawn as the others, nothing is lost.
