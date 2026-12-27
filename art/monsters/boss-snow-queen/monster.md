# The Snow Queen and her guard

![The Snow Queen and her guard](concept.png)

## Idea

Three things: a rank of shields, a mirror, a lake that is your lens.

## Inspiration

Andersen, 1844, public domain; read again in English for this card. The guard is his: living flakes, "some looked like large ugly porcupines; others like snakes knotted together, with their heads sticking out; and others, again, like small fat bears, with the hair standing on end". So is the lake, "cracked in a thousand pieces, but each piece was so like the other", with the queen in the middle of it, that she calls the *Mirror of Reason* (in some translations, *of Understanding*); and the troll's mirror, in splinters. Of herself he says: a lady, tall, of a dazzling whiteness, "her cloak and cap were of snow". `bosses6.md` is right, but for one thing: the lake is her seat; he speaks of no throne on it. **Ours**: the brooch, the heart, the cracks as a lens. She has furs, a round cap, tails of ermine, her eyes cast down; **no crown, no braid, no blue dress, no wand, no sleigh**: nothing of a later film or novel.

## Fight

As in `target/design/bosses6.md`. In short:

- **Weak points**: a flake, by its kind: hedgehog **blue**, snakes **green**, bear **red**, from behind and from the sides, never from in front; the clasp, **green**, from in front; the heart, **red**, from in front.
- **Without their colors**: the kind of the flake tells its color; the clasp is a ring with a pin, the heart is cracked.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side.

![Gliding](shape.png) ![Seated](shape-seated.png) ![Hedgehog](shape-hedgehog.png) ![Snakes](shape-snakes.png) ![Bear](shape-bear.png) ![Splinter](shape-splinter.png)

**Each body in its own file**: the queen (two poses), three flakes, a splinter.

| File | Size | Colored part | Point |
|---|---|---|---|
| `shape`, gliding | 60 by 66 | `g` (18, 46, 42, 66), 24 by 19: front 100 %, sides 47 % | (30, 33), her head |
| `shape-seated` | 72 by 63 | `r` (21, 35, 51, 63), 30 by 28: front 100 %, sides 50 % | (36, 26), her head |
| `shape-hedgehog` | 30 by 31 | `b` (0, 0, 30, 21): behind 100 %, sides 90 %, front 0 | (15, 16) |
| `shape-snakes` | 30 by 34 | `g` (2, 6, 28, 26), 26 by 19: sides 58 %, behind 31 %, front 0 | (15, 19) |
| `shape-bear` | 30 by 32 | `r` (1, 1, 29, 22), 28 by 20: behind and sides 50 %, front 0 | (15, 17) |
| `shape-splinter` | 38 by 8 | `m`, all of it; its two long sides are straight, so that a bounce can be read | (19, 4) |

- **Order**: the queen, then her clasp or her heart. Clasp and heart are two parts, never in the same file.
- **A kind, a color**: the rank mixes the three kinds in place of giving each kind three colors. To have a hedgehog in red, read `b` as `r`; but its outline then lies.
- **Hearts larger than asked** (16 by 16): green waves pass 18 cells, red ones 20.
- **Side by side**: 28 cells from one flake to the next, the shields touch and cover one another.
