# The Star-nosed Mole

![The Star-nosed Mole](concept.png)

## Idea

Shut the hole before it, and be at the one behind.

## Inspiration

*Condylura cristata*, the wet lowlands of eastern North America. Checked: **22 rays**, eleven on each side of the nose, some 25,000 organs of touch on them; all but blind; the fastest eater among mammals, 120 ms at best and some 230 on average to find and eat a thing (K. C. Catania), of which *about 8 ms to decide*: "a hundredth of a second" is right. Its tail swells with fat in winter; it swims; its fur lies both ways, so it can run backward in a tunnel. **A liberty to know**: a mole can also turn round in there. Ours cannot. **Ours**: round, velvet, eyes shut; two shovels for hands, tied up in a dock leaf once they are hurt; and, backing out, *its nose bent over its own back to feel who is there*. Nothing is pink: the star is red, or dark when it is folded.

## Fight

As in `target/design/bosses10.md`. In short:

- **It comes up** (`shape-shut`): star folded like a bud, backs of its hands to you; nothing to hit. The blow, then `shape`: *the next part turned to you*, a palm or the open star.
- **Bumped** (`shape-bumped`): rays crumpled, crosses for eyes; on the ridge, against the slab.
- **It backs out** (`shape-backs`), tail and soles first, *upward in the drawing*. The star looks backward over its rump, a palm on each side. All that is left is bare from behind and the sides; the ridge side is shut by its body for the star.
- *A hand gone*: tied up in a leaf, in every pose.
- **Stage 3**, `shape-sweeps`: its nose swung to one side.

## Level

77: two things at once, what is shut and what is left open, and to be elsewhere in time.

## Letters and colors

- `b` its left hand in the drawing, `g` the right one, `r` the star; `#` edges, claws, soles; `o` fur, leaf, stone, earth.
- **Without color**, as in the last chapters: blue, thin lines; green, three bars; red, two wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![Its left hand](shape.png) ![The other](shape-green.png) ![Its star](shape-red.png) ![Shut](shape-shut.png) ![Full of earth](shape-throws.png) ![It sweeps](shape-sweeps.png) ![Bumped](shape-bumped.png) ![Backing out](shape-backs.png) ![Stage 3](shape-backs-red.png) ![Hole](shape-hole.png) ![Ridge](shape-ridge.png) ![Where it digs](shape-ridge-high.png) ![Slab](shape-slab.png) ![Not there](shape-slab-gone.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 71 by 69 | (35, 30) | head out: one palm. `b` (4, 29, 24, 50), 20 by 21: front 90 %, front left 94 %, left 57 %, behind left 43 % |
| `shape-green` | 71 by 69 | (35, 30) | the other palm. `g` (46, 28, 67, 51), 21 by 23: behind right 45 %, right 65 %, front right 100 %, front 90 %, front left 23 % |
| `shape-red` | 71 by 69 | (35, 30) | the star, open. `r` (19, 33, 51, 69), 32 by 36: right 67 %, front right 97 %, front 100 %, front left 97 %, left 67 % |
| `shape-shut` | 71 by 69 | (35, 30) | head out, all turned away |
| `shape-shut-green` | 71 by 69 | (35, 30) | stage 2 |
| `shape-shut-red` | 71 by 69 | (35, 30) | stage 3 |
| `shape-throws` | 71 by 69 | (35, 30) | hands back, full of earth |
| `shape-throws-green` | 71 by 69 | (35, 30) | stage 2 |
| `shape-throws-red` | 71 by 69 | (35, 30) | stage 3 |
| `shape-sweeps` | 71 by 69 | (35, 30) | its nose swung to the left of the drawing; mirror it for the right |
| `shape-sweeps-green` | 71 by 69 | (35, 30) | stage 2 |
| `shape-sweeps-red` | 71 by 69 | (35, 30) | stage 3 |
| `shape-bumped` | 71 by 69 | (35, 30) | star against the slab; drawn, not to be hit |
| `shape-bumped-green` | 71 by 69 | (35, 30) | stage 2 |
| `shape-bumped-red` | 71 by 69 | (35, 30) | stage 3 |
| `shape-backs` | 73 by 58 | (36, 35) | backing out, tail first: all bare. `r` (19, 9, 52, 42), 33 by 33: behind 97 %, behind right 76 %, right 30 %, behind left 52 %. `b` (0, 33, 17, 52), 17 by 19: behind 41 %, front right 28 %, front 41 %, front left 59 %, left 89 %, behind left 100 %. `g` (54, 33, 73, 53), 19 by 20: behind 74 %, behind right 100 %, right 85 %, front right 55 %, front 53 %, front left 26 % |
| `shape-backs-green` | 73 by 58 | (36, 35) | stage 2. `r` (19, 9, 52, 42), 33 by 33: behind 97 %, behind right 76 %, right 30 %, behind left 52 %. `g` (54, 33, 73, 53), 19 by 20: behind 74 %, behind right 100 %, right 85 %, front right 55 %, front 53 %, front left 26 % |
| `shape-backs-red` | 73 by 58 | (36, 35) | stage 3, only the star. `r` (19, 9, 52, 42), 33 by 33: behind 97 %, behind right 76 %, right 30 %, behind left 52 % |
| `shape-hole` | 43 by 44 | (22, 22) | a hole, 40 across inside its rim of earth; drawn only |
| `shape-ridge` | 24 by 24 | (12, 12) | one length of ridge, 24; drawn only |
| `shape-ridge-high` | 32 by 24 | (16, 12) | the length where it is now; drawn only |
| `shape-slab` | 48 by 48 | (24, 24) | the slab, called; armor |
| `shape-slab-gone` | 48 by 48 | (24, 24) | **not there**: its outline in dashes; drawn only |
| `shape-lump` | 10 by 10 | (5, 5) | a lump of earth |

## Joints and centers

- Head out: its point is the middle of the hole. Backing out: the middle of its body.
- **The ridge** runs up and down in its file; the two ends match: lay lengths 24 apart from one hole to the next, turned to the tunnel, the last one stretched or cut under the hole. `high` replaces the length it is in, and the one before it goes low again.
- **Bumped**: its point 50 from the middle of the slab, on the ridge it came by, its nose to the slab.
- Fireflies of the slab: 17 cells from its middle, at four corners.

## To integrate it

- It has: goes under and comes up, strikes, fans, lanes, two drawings.
- It lacks: tunnels; going back by where it came.
- Head out 64 by 55 with its hands (54 by 48 said the text); backing out 73 by 58 (52 by 46), tail and claws included, 47 by 40 for its body.
- **Backing out, its behind goes first**: move it toward the top of the drawing. Keep it turned as the tunnel lies; do not turn it to the player. Stop it with its point on the middle of the hole or a little past: its body covers the ridge's end.
- From the tunnel's side one hits the hands a little (41 to 53 %), never the star.
- *Fireflies on the slab's corners must go while it is there*: 20 cells from what is bare.
- The hole and the ridge are ground: under everything, no body.
