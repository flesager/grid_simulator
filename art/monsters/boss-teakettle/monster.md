# The Teakettle

![The Teakettle](concept.png)

## Idea

What it wears, it is. Give it a red leaf.

## Inspiration

*Bunbuku Chagama*, a tale of Japan. Checked: printed as the legend of the temple Morin-ji in a booklet dated 1587 that is more likely of about 1700; picture books of the first half of the 18th century; told in English by Mitford (1871) and Mrs. James (1886), all in the public domain. The kettle, set on the fire, puts out a head, a tail, *or legs as well*; a tinker buys it, it dances on a rope for him, and he grows rich; in one old form the creature is a fox. So **"of the last century but one and older" in `bosses11.md` should be "printed since about 1700"**. *The leaf on the head* is of the tales of tanuki in general, not of this one: say so. *That they shared the money* is not in the old texts as summed up where I read: he grows rich by it and brings the kettle back to the temple. **Ours**: three leaves, three shapes, and a paw it forgot. Drawn as the animal is, a raccoon dog: dark round the eyes, pale brow and muzzle, small round ears, *no rings on its tail* (that is a raccoon). No joke of anatomy, no hat, no flask, and no temple.

## Fight

As in `target/design/bosses11.md`. In short:

- **A blue leaf**: `shape-kettle`, cold iron, its spout to the front, a paw at its side. Its lid rattles (`kettle-rattles`), it rolls (`kettle-rolls`, `-2`), it ends on its side (`kettle-side`), its mouth to the front, the next part out of it. It tips (`kettle-pours`): steam.
- **A green leaf**: `shape-umbrella`, `-2`, a paper umbrella, spun, a paw to the front *where the gap of the ring is*. Shut (`umbrella-shut`): the next part out of its skirt, in front.
- **A red leaf** (`shape-boils`): the kettle on the fire, four legs, lid in the air, holding its belly: all that is left bare in front.
- **Between two leaves**: `shape`, itself, round and very sorry, as it trots to a tree and climbs in.
- Stage 3: `shape-tail-out` from one of the two trees that rustle.
- *Belly gone*: a mended plate on it. *Back gone*: two.

## Level

86, short, one joke.

## Letters and colors

- `r` belly, `g` back, `b` tail, *in that order*; `#` edges, brow, rivets, paws; `o` iron, paper, fur.
- **It wears the color of its leaf, dull**: the `o` cells of the kettle, of the umbrella and of the boiling kettle at 30 % of blue, green, red (not those inside a weak part: its sign stays dark). Itself: brown, (68, 58, 52). Without color the three shapes say it.
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a sewn or mended place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![Itself](shape.png) ![A kettle](shape-kettle.png) ![Its lid rattles](shape-kettle-rattles.png) ![It pours](shape-kettle-pours.png) ![It rolls](shape-kettle-rolls.png) ![On its side](shape-kettle-side.png) ![Its back](shape-kettle-side-green.png) ![Its tail](shape-kettle-side-blue.png) ![An umbrella](shape-umbrella.png) ![Shut](shape-umbrella-shut.png) ![On the boil](shape-boils.png) ![Stage 2](shape-boils-green.png) ![Stage 3](shape-boils-blue.png) ![Needles](shape-leaf-blue.png) ![An oval](shape-leaf-green.png) ![A hand](shape-leaf-red.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 64 by 80 | (33, 42) | itself; stage 1 |
| `shape-green` | 64 by 80 | (33, 42) | stage 2, its belly gone |
| `shape-blue` | 64 by 80 | (33, 42) | stage 3, belly and back gone |
| `shape-kettle` | 64 by 80 | (33, 42) | the kettle |
| `shape-kettle-green` | 64 by 80 | (33, 42) | stage 2 |
| `shape-kettle-blue` | 64 by 80 | (33, 42) | stage 3 |
| `shape-kettle-rattles` | 64 by 80 | (33, 42) | its lid rattles |
| `shape-kettle-rattles-green` | 64 by 80 | (33, 42) | stage 2 |
| `shape-kettle-rattles-blue` | 64 by 80 | (33, 42) | stage 3 |
| `shape-kettle-pours` | 64 by 80 | (33, 42) | it tips, to the front |
| `shape-kettle-pours-green` | 64 by 80 | (33, 42) | stage 2 |
| `shape-kettle-pours-blue` | 64 by 80 | (33, 42) | stage 3 |
| `shape-kettle-side` | 64 by 80 | (33, 42) | on its side: its belly. `r` (18, 44, 48, 66), 30 by 22: right 68 %, front right 90 %, front 100 %, front left 90 %, left 64 % |
| `shape-kettle-side-green` | 64 by 80 | (33, 42) | its back. `g` (22, 44, 44, 65), 22 by 21: right 57 %, front right 92 %, front 100 %, front left 92 %, left 62 % |
| `shape-kettle-side-blue` | 64 by 80 | (33, 42) | its tail. `b` (22, 48, 43, 68), 21 by 20: behind right 38 %, right 85 %, front right 100 %, front 100 %, front left 100 %, left 80 % |
| `shape-umbrella` | 64 by 80 | (33, 42) | the umbrella, open |
| `shape-umbrella-green` | 64 by 80 | (33, 42) | stage 2 |
| `shape-umbrella-blue` | 64 by 80 | (33, 42) | stage 3 |
| `shape-umbrella-2` | 64 by 80 | (33, 42) | the same, an eighth of a turn less half on |
| `shape-umbrella-2-green` | 64 by 80 | (33, 42) | stage 2 |
| `shape-umbrella-2-blue` | 64 by 80 | (33, 42) | stage 3 |
| `shape-umbrella-shut` | 64 by 80 | (33, 42) | shut: its belly. `r` (18, 46, 48, 65), 30 by 19: behind right 21 %, right 84 %, front right 96 %, front 100 %, front left 96 %, left 84 %, behind left 21 % |
| `shape-umbrella-shut-green` | 64 by 80 | (33, 42) | its back. `g` (22, 46, 44, 64), 22 by 18: behind right 26 %, right 72 %, front right 100 %, front 100 %, front left 96 %, left 72 %, behind left 26 % |
| `shape-umbrella-shut-blue` | 64 by 80 | (33, 42) | its tail. `b` (22, 47, 43, 66), 21 by 19: behind right 43 %, right 89 %, front right 100 %, front 100 %, front left 100 %, left 84 %, behind left 43 % |
| `shape-boils` | 64 by 80 | (33, 42) | on the boil: all bare. `b` (44, 29, 63, 49), 19 by 20: behind 53 %, behind right 82 %, right 100 %, front right 100 %, front 53 %. `g` (0, 30, 22, 50), 22 by 20: behind 59 %, front 59 %, front left 91 %, left 100 %, behind left 79 %. `r` (17, 49, 49, 69), 32 by 20: front right 39 %, front 69 %, front left 41 % |
| `shape-boils-green` | 64 by 80 | (33, 42) | stage 2. `b` (44, 29, 63, 49), 19 by 20: behind 53 %, behind right 82 %, right 100 %, front right 100 %, front 53 %. `g` (0, 30, 22, 50), 22 by 20: behind 59 %, front 59 %, front left 91 %, left 100 %, behind left 79 % |
| `shape-boils-blue` | 64 by 80 | (33, 42) | stage 3. `b` (44, 29, 63, 49), 19 by 20: behind 53 %, behind right 82 %, right 100 %, front right 100 %, front 53 % |
| `shape-kettle-rolls` | 53 by 54 | (28, 27) | it rolls to the front, its axis across; armor |
| `shape-kettle-rolls-2` | 53 by 54 | (28, 27) | the same, half a turn on |
| `shape-leaf-blue` | 18 by 20 | (9, 10) | the leaf on its head: needles |
| `shape-leaf-green` | 16 by 20 | (8, 10) | an oval |
| `shape-leaf-red` | 20 by 20 | (10, 11) | a hand |
| `shape-lid` | 22 by 22 | (11, 11) | its lid alone |
| `shape-tail-out` | 12 by 25 | (6, 3) | a tail out of a tree; drawn only |
| `shape-puff` | 12 by 10 | (6, 5) | steam, that flies |
| `shape-drop` | 6 by 7 | (3, 3) | a drop, that flies |

## Joints and centers

- One point for all three shapes: the middle of the kettle, of the umbrella, of the animal. *It changes point on point.*
- **The leaf on its head**, its point from the body's: kettle, umbrella (0, 0), on the knob; itself and on the boil (0, -13); on its side (0, -14); shut umbrella (0, -14). It is drawn over the body, a dark line round it in the file, *and is how one knows what it is before it has finished coming out*.
- Steam leaves the spout 34 in front of the point; drops leave the umbrella's rim, 31.
- `tail-out`: its root is at the point; put that 20 cells from the middle of the tree, the tail outward.

## To integrate it

- It has: three drawings (`poses`), rolls (`Settle`, `Roll`), fans, rings, wind; up in a tree from 81.
- It lacks: the shape by the leaf.
- **Sizes**: kettle 54 by 51 with spout and paw (52 by 46); umbrella 62 across, 69 with the paw; itself 43 by 56 with its tail (50 by 40); on the boil 63 by 75, its lid included. One box of 64 by 80; `kettle-rolls` 53 by 54, *which fits its lane of 52 only just: make the lane 54*.
- `kettle-side`, `umbrella-shut`, `boils`: **front to the player**.
- `kettle-rolls` lies as it rolls: do not turn it by a quarter again.
- The wind and the spin: change `umbrella` and `umbrella-2`, do not turn the file, or its paw turns with it.
