# The Dung Beetle

![The Dung Beetle](concept.png)

## Idea

Turn its ball to glass: it slips.

## Inspiration

Nature, and **true**: it rolls its ball backward, head down, pushing with its hind legs; before it goes it climbs on the ball and turns round, to find its way in the sky; one kind of South Africa, *Scarabaeus satyrus*, steers by the Milky Way (Dacke and others, *Current Biology*, 2013: tried under the stars of a planetarium). `bosses7.md` is right, but for a detail: this is known of that kind, that goes by night, not of all. **Only the insect**: no amulet, no god, no sun disk, no wings spread, nothing Egyptian.

## Fight

As in `target/design/bosses7.md`. In short:

- **Weak points**: two wing cases, **green**, from behind and from the sides; its belly, **red**, when it lies on its back.
- **Without its colors**: grooves along the cases; two wide bars across the belly.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it, turn it round it. It is written in each file as well. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side, dark cells of the shell counted as solid.

**Dark shells**: made of `o`, solid dark cells, inside a white edge, `#`, as the Magnetic Mountain is. The edge must stay whole: it is what one sees on dark ground, the dark is what one sees on pale sand; and it keeps the dark cells from being taken for a colored part.

![It pushes](shape.png) ![Its cases gone](shape-bare.png) ![The sky](shape-sky.png) ![On its back](shape-back.png) ![Its belly](shape-back-bare.png) ![Sand](shape-ball-30.png) ![Glass](shape-ball-30-glass.png) ![The largest](shape-ball-60.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 62 by 60 | (31, 30) | it pushes, hind legs up on the ball. `g` left (9, 9, 30, 30), right (32, 9, 53, 30): behind 62 %, sides 48 % |
| `shape-bare` | 62 by 60 | (31, 30) | the same, its cases gone: thin wings, nothing to hit |
| `shape-run` | 64 by 52 | (32, 22) | it runs after its ball |
| `shape-run-bare` | 64 by 52 | (32, 22) |  |
| `shape-sky` | 64 by 48 | (32, 23) | on its hind legs, it looks at the sky |
| `shape-sky-bare` | 64 by 48 | (32, 23) |  |
| `shape-back` | 72 by 59 | (36, 28) | on its back, its cases spread. `g` (0, 8, 23, 33) and (49, 8, 72, 33): sides 100 %; `r` (21, 11, 51, 34), 30 by 23: behind 73 % |
| `shape-back-bare` | 56 by 59 | (28, 28) | `r` (13, 11, 43, 34): behind 73 %, sides 39 % |
| `shape-ball-20` | 20 by 20 | (10, 10) | sand |
| `shape-ball-20-glass` | 20 by 20 | (10, 10) | glass: a ring, empty inside |
| `shape-ball-30` | 30 by 30 | (15, 15) | sand |
| `shape-ball-30-glass` | 30 by 30 | (15, 15) | glass: a ring, empty inside |
| `shape-ball-45` | 45 by 45 | (22, 22) | sand |
| `shape-ball-45-glass` | 45 by 45 | (22, 22) | glass: a ring, empty inside |
| `shape-ball-60` | 60 by 60 | (30, 30) | sand |
| `shape-ball-60-glass` | 60 by 60 | (30, 30) | glass: a ring, empty inside |

- **Which way it goes**: its head is in front, downward, *and it goes backward*, upward here. The middle of the ball lies behind the point by 27 cells and half the ball.
- **Order**: left case, shell, right case; on its back, the belly after the left case.
- **The shell alone is 44 by 47**; legs make it 62 by 60. The rest of the size asked is there.
- **Sand is drawn with `#`**, for want of a letter of its own: it smothers, it does not reflect. Four sizes, 20 for the new ball.
- **It looks at the sky**: seen from above, two large round eyes look straight at the player. That is the joke: keep it a full second.
