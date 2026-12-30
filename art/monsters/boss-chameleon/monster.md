# The Chameleon

![The Chameleon](concept.png)

## Idea

Sing another color at its tree: it does not know what to be.

## Inspiration

The animal. Checked: Aristotle describes it at length (*History of Animals*, book II, chapter 11: chapter 7 in some numberings): its two eyes turned round every way, its five toes parted in two groups, its color that *changes as it fills itself with air*, all over, eyes and tail with it. That is why **its throat swells before the tongue**. Its color comes from tiny crystals in its skin, whose distance it changes (Teyssier and others, 2015, on the panther chameleon of Madagascar): calm it is green or blue, before a rival yellow and red. **To correct in `bosses11.md`**: "it does not change to hide" is too much; the same study counts hiding among the uses, with showing off and warmth. *"It does not only hide: it blushes"* is exact. **Ours**: half one color and half another, on its back; a crest like a small crown, a saw down its back. After no character: a real animal seen from above, its tail a watch spring.

## Fight

As in `target/design/bosses11.md`. In short:

- **In its tree** (`shape-tree`): a face, a saw, a curled tail, over the leaves; the rest is under them. *Drawn only, no body.* Its eyes look two ways; `tree-looks`, both on you and the mouth open: the tongue is next; `tree-next`, one of them on the next tree.
- **It walks** (`shape`, `walks-2`), rocking: change the two drawings every 25 ticks or so, now and then back again.
- **After the tongue** (`shape-beside`): the next part alone, bare in front. Crest: it bows. Flank: it stands across. Throat: its chin is up.
- **Its tree turned** (`shape-back`): on its back, two colors at once, all that is left bare, from the left and from the right; the crest from the front as well.
- *Crest gone*: a sewn brow. *Crest and flank gone*: a sewn flank too.

## Level

81, the first of the garden, for whoever has just learned to teach a tree.

## Letters and colors

- `b` crest, `g` flank, `r` throat; `#` edges, feet, saw, marks; `o` its coat.
- **Its coat wears its tree's color, dull**: give the `o` cells 30 % of that color over (30, 30, 30), *but not those inside a weak part: they are its sign, and stay dark*; `garden/bosses-real-size.png` shows it. In `shape-back`, cells left of the point the old color, right of it the new one: *and without color, bars on the left half of the belly, spots on the right one*.
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a sewn or mended place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![It walks](shape.png) ![Stage 2](shape-green.png) ![Stage 3](shape-red.png) ![The tongue is next](shape-tongue.png) ![Its crest](shape-beside.png) ![Its flank](shape-beside-green.png) ![Its throat](shape-beside-red.png) ![On its back](shape-back.png) ![In its tree](shape-tree.png) ![It looks at you](shape-tree-looks.png) ![The next tree](shape-tree-next.png) ![The tongue](shape-tongue-tip.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 76 by 95 | (37, 48) | it walks, step 1; stage 1 |
| `shape-green` | 76 by 95 | (37, 48) | stage 2, no crest |
| `shape-red` | 76 by 95 | (37, 48) | stage 3, no crest, its flank sewn |
| `shape-walks-2` | 76 by 95 | (37, 48) | step 2 |
| `shape-walks-2-green` | 76 by 95 | (37, 48) | stage 2 |
| `shape-walks-2-red` | 76 by 95 | (37, 48) | stage 3 |
| `shape-tongue` | 76 by 95 | (37, 48) | both eyes on you, throat swollen, mouth open, on the ground |
| `shape-tongue-green` | 76 by 95 | (37, 48) | stage 2 |
| `shape-tongue-red` | 76 by 95 | (37, 48) | stage 3 |
| `shape-beside` | 76 by 95 | (37, 48) | beside its tree: its crest. `b` (27, 69, 47, 86), 20 by 17: behind right 22 %, right 94 %, front right 100 %, front 100 %, front left 100 %, left 94 %, behind left 24 % |
| `shape-beside-green` | 76 by 95 | (37, 48) | its flank. `g` (22, 43, 47, 67), 25 by 24: front right 41 %, front 96 %, front left 44 % |
| `shape-beside-red` | 76 by 95 | (37, 48) | its throat. `r` (22, 65, 52, 87), 30 by 22: behind right 33 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 30 % |
| `shape-back` | 76 by 95 | (37, 48) | on its back: all bare. `g` (26, 21, 48, 41), 22 by 20: behind right 29 %, right 60 %, front right 38 %, front left 33 %, left 60 %, behind left 29 %. `r` (22, 41, 52, 63), 30 by 22: behind right 45 %, right 91 %, left 82 %, behind left 45 %. `b` (27, 78, 47, 95), 20 by 17: right 88 %, front right 100 %, front 100 %, front left 100 %, left 94 % |
| `shape-back-green` | 76 by 95 | (37, 48) | stage 2. `g` (26, 21, 48, 41), 22 by 20: behind right 29 %, right 60 %, front right 38 %, front left 33 %, left 60 %, behind left 29 %. `r` (22, 41, 52, 63), 30 by 22: behind right 45 %, right 91 %, left 82 %, behind left 45 % |
| `shape-back-red` | 76 by 95 | (37, 48) | stage 3. `r` (22, 40, 52, 63), 30 by 23: behind right 45 %, right 87 %, left 78 %, behind left 45 % |
| `shape-tree` | 76 by 95 | (37, 48) | up in its tree, whole; drawn only |
| `shape-tree-green` | 76 by 95 | (37, 48) | the same, no crest: stages 2 and 3 |
| `shape-tree-looks` | 76 by 95 | (37, 48) | both eyes on you, mouth open |
| `shape-tree-looks-green` | 76 by 95 | (37, 48) | the same, no crest |
| `shape-tree-next` | 76 by 95 | (37, 48) | one eye, left of the drawing, on the next tree |
| `shape-tree-next-green` | 76 by 95 | (37, 48) | the same, no crest |
| `shape-tongue-tip` | 14 by 18 | (7, 9) | the end of its tongue, a cup, to the front |
| `shape-tongue-piece` | 6 by 12 | (3, 6) | the tongue behind it, 12 cells long: repeat it |
| `shape-eye` | 14 by 14 | (7, 7) | one eye in its turret, looking to the front |

## Joints and centers

- Its point is the middle of its back. **In a tree, that point lies on the middle of the tree**: face, saw and tail all fit in the 48 by 48 of it.
- The mouth is 19 cells in front of the point in the tree, 34 on the ground: the tongue starts there.
- The eyes: (-10, 8) and (10, 8) from the point in a tree; (-11, 23) and (8, 23) in `shape`. `shape-eye`, laid there and turned, makes them follow somebody.
- `tree-next` looks left in the drawing: mirror it for a tree on the right.

## To integrate it

- It has: aloft and down (`climbs`, the Storm Cloud), lanes, fans, on its back (the Dahu).
- It lacks: up in a tree and out of reach; told that its tree turned.
- **Sizes**: walking 46 by 87, crest to tail (80 by 40 said the text); on its back 62 by 95 with legs and crest; standing across, for its flank, 76 by 52. All in one box.
- `beside`: *turn it so that its front looks at the player*, and keep it so for the 1.7 s.
- `back`: lay it with a flank to the player, not the head: from straight ahead the crest hides the throat and the flank.
- In a tree draw it **over** the leaves, at full strength, and put the tag of the tree at its edge, not under the face: tag 31 cells behind the point.
