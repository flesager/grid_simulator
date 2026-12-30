# The Wolf in Sheep's Clothing

![The Wolf in Sheep's Clothing](concept.png)

## Idea

All bleat blue. One of them has a big step.

## Inspiration

A Greek fable. Checked: the oldest known telling is that of Nikephoros Basilakes, in his exercises of rhetoric, 12th century: the wolf puts on a sheepskin, grazes with the flock, is shut in with it at night, and *the shepherd, who wants his supper, takes his knife and picks him*. Its moral is that who does wrong pays for it, not that one should beware of flatterers. The words are older than the fable: Matthew 7:15. Laurentius Abstemius (15th century) has another: the shepherd hangs him from a tree, and says to those who wonder *"the skin is a sheep's, the deeds are a wolf's"*: which is this fight in one line. No blood here, no knife. **Ours**: he is thin, he is ashamed, and he has begun to like grass. After no wolf of a film or a picture book: from above, four paws, a long face, no clothes but the fleece.

## Fight

As in `target/design/bosses11.md`. In short:

- **The flock**: `shape-sheep` and `shape-sheep-2`, *for the five and for him*: the drawing is the same, on purpose. `sheep-bleats` as a ring leaves; `sheep-looks` now and then.
- **A sheep one hits** bolts: `sheep-bolts`.
- **He will jump**: `sheep-lip`, one long tooth out of the coat. Then `sheep-jumps`: claws, and a tail.
- **He trips over the hem** (`shape-trips`): half out of his coat, the next part bare in front.
- **The coat flies off** (`shape-coat` goes its own way, turning): `shape-bare`, he sits there before everybody, a paw at his mouth, all that is left bare in front.
- **He snatches it up**: `shape` and `shape-runs-2`, the coat in his mouth. Then he is `shape-sheep` again.
- *Ear gone*: a sewn place where it was. *Back gone*: another on his back. In the coat nothing of it shows.

## Level

82: a coat, and a step. After `arbour`, where a blue wave was broad.

## Letters and colors

- `b` ear, `g` back, `r` belly; `#` fleece, edges, paws; `o` his gray coat, dark faces, curls.
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a sewn or mended place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![A sheep](shape-sheep.png) ![It bleats](shape-sheep-bleats.png) ![It looks aside](shape-sheep-looks.png) ![One tooth](shape-sheep-lip.png) ![He jumps](shape-sheep-jumps.png) ![It bolts](shape-sheep-bolts.png) ![His coat](shape-coat.png) ![His ear](shape-trips.png) ![His back](shape-trips-green.png) ![His belly](shape-trips-red.png) ![Before everybody](shape-bare.png) ![Stage 3](shape-bare-red.png) ![He runs](shape.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 64 by 74 | (34, 40) | he runs, his coat in his mouth, step 1; stage 1 |
| `shape-green` | 64 by 74 | (34, 40) | stage 2, one ear |
| `shape-red` | 64 by 74 | (34, 40) | stage 3, one ear, his back sewn |
| `shape-runs-2` | 64 by 74 | (34, 40) | step 2 |
| `shape-runs-2-green` | 64 by 74 | (34, 40) | stage 2 |
| `shape-runs-2-red` | 64 by 74 | (34, 40) | stage 3 |
| `shape-trips` | 64 by 74 | (34, 40) | the hem under his foot: his ear. `b` (23, 52, 43, 74), 20 by 22: right 77 %, front right 100 %, front 100 %, front left 100 %, left 82 % |
| `shape-trips-green` | 64 by 74 | (34, 40) | his back. `g` (22, 43, 46, 64), 24 by 21: right 71 %, front right 100 %, front 100 %, front left 100 %, left 48 % |
| `shape-trips-red` | 64 by 74 | (34, 40) | his belly. `r` (20, 46, 49, 67), 29 by 21: front right 74 %, front 90 %, front left 73 % |
| `shape-bare` | 64 by 74 | (34, 40) | without his coat: all bare. `b` (2, 21, 26, 38), 24 by 17: behind 50 %, front 46 %, front left 100 %, left 100 %, behind left 86 %. `g` (41, 21, 64, 42), 23 by 21: behind 78 %, behind right 96 %, right 100 %, front right 91 %, front 43 %, behind left 36 %. `r` (19, 47, 49, 68), 30 by 21: front right 67 %, front 87 %, front left 75 %, left 24 % |
| `shape-bare-green` | 64 by 74 | (34, 40) | stage 2. `g` (41, 21, 64, 42), 23 by 21: behind 78 %, behind right 96 %, right 100 %, front right 91 %, front 43 %, behind left 36 %. `r` (19, 47, 49, 68), 30 by 21: front right 67 %, front 87 %, front left 75 %, left 24 % |
| `shape-bare-red` | 64 by 74 | (34, 40) | stage 3. `r` (19, 47, 49, 68), 30 by 21: front right 67 %, front 87 %, front left 75 %, left 24 % |
| `shape-sheep` | 44 by 46 | (22, 24) | a sheep, or he; it runs, step 1 |
| `shape-sheep-2` | 44 by 46 | (22, 24) | step 2 |
| `shape-sheep-looks` | 44 by 46 | (22, 24) | it looks aside; mirror it for the other side |
| `shape-sheep-bleats` | 44 by 46 | (22, 24) | it bleats; so does he |
| `shape-sheep-bolts` | 44 by 46 | (22, 24) | it was hit, and bolts |
| `shape-sheep-lip` | 44 by 46 | (22, 24) | he: one tooth shows |
| `shape-sheep-jumps` | 44 by 46 | (22, 24) | he, in the air |
| `shape-coat` | 34 by 28 | (17, 16) | the coat alone, flat; armor, or drawn only |

## Joints and centers

- Two bodies: **the wolf**, his point the middle of his chest; **a sheep**, its point the middle of its fleece. In `trips` his point is the same as that of the fleece he lies in: *replace `shape-sheep` by `shape-trips` point on point*.
- The coat leaves from the wolf's point. In `shape` it hangs at (-14, 20) from it, already drawn.
- The mouth, where a ring starts: 19 cells in front of a sheep's point.

## To integrate it

- It has: several bodies and their places (`Flock`), lanes, strikes, two drawings for one body.
- It lacks: rings in a coat; the coat that comes off and goes elsewhere.
- **Sizes**: a sheep is *30 across and 39 long* with its head and tail, so that six side by side with 2 between make the 190 of the text (34 by 28 there); its files are 44 by 46 because of the jump. The wolf runs 73 long, tail and all, and 51 wide with the coat in his mouth; bare he is 62 by 57 with his tail (58 by 34): three parts of the least size need that.
- **In `trips` and `bare` his front must look at the player.** After the run he is past the player: let him roll over and end facing back.
- *He must never be told by his place or his step but when he bleats*: change `sheep` and `sheep-2` for all six at the same ticks, or each at random, him too.
- A sheep has nothing to hit: it reflects, and 0.8 s of any color makes it bolt.
