# The Hourglass

![The Hourglass](concept.png)

## Idea

Melt the trickle, and time stands still.

## Inspiration

An object, old and of all; sand glasses are seen in Europe from the 14th century (*from memory, not checked*). No tale, no figure of Time with a scythe. **Ours**: the trickle that sets, the hanging shots, the weather on the side where the sand runs.

## Fight

As in `target/design/bosses7.md`. In short:

- **Weak points**: its neck, **red**, open in front at all times; a hinge at each end, **blue**, bare when it turns over and when time stands still; behind, the spindle, **green**.
- **Without its colors**: thin lines on the hinges, bars on the spindle; the neck has a trail of dots as it runs, three wide bars once it is set.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it, turn it round it. It is written in each file as well. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side, dark cells of the shell counted as solid.

**Dark shells**: made of `o`, solid dark cells, inside a white edge, `#`, as the Magnetic Mountain is. The edge must stay whole: it is what one sees on dark ground, the dark is what one sees on pale sand; and it keeps the dark cells from being taken for a colored part.

![Runs](shape.png) ![Two thirds](shape-2.png) ![Set](shape-set-2.png) ![Turns over](shape-turn-1.png) ![The spindle](shape-spindle-2.png) ![The spindle, set](shape-spindle-set-3.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 118 by 69 | (59, 38) | runs, all the sand on the left, hinges shut. `r` (50, 26, 68, 50), 18 by 24: front 100 % |
| `shape-2` | 118 by 69 | (59, 38) | two thirds left |
| `shape-3` | 118 by 69 | (59, 38) | two thirds right |
| `shape-4` | 118 by 69 | (59, 38) | all on the right |
| `shape-set-1` | 124 by 69 | (62, 38) | set, hinges bare. `r` (53, 26, 71, 50); `b` (0, 29, 19, 48) and (106, 29, 124, 47): from its own end 95 %, front and behind 17 % |
| `shape-set-2` | 124 by 69 | (62, 38) |  |
| `shape-set-3` | 124 by 69 | (62, 38) |  |
| `shape-set-4` | 124 by 69 | (62, 38) |  |
| `shape-turn-1` | 124 by 69 | (62, 38) | turns over, hinges bare, still running |
| `shape-turn-4` | 124 by 69 | (62, 38) |  |
| `shape-spindle-1` | 118 by 69 | (59, 38) | hinges gone, runs. `g` (46, 0, 72, 21), 26 by 21: behind 77 % |
| `shape-spindle-2` | 118 by 69 | (59, 38) |  |
| `shape-spindle-3` | 118 by 69 | (59, 38) |  |
| `shape-spindle-4` | 118 by 69 | (59, 38) |  |
| `shape-spindle-set-1` | 118 by 69 | (59, 38) |  |
| `shape-spindle-set-2` | 118 by 69 | (59, 38) |  |
| `shape-spindle-set-3` | 118 by 69 | (59, 38) |  |
| `shape-spindle-set-4` | 118 by 69 | (59, 38) |  |

- **It turns round the point**, the middle of the neck. Half a turn puts the spindle's side in front: *that is when the green is yours*.
- **The number in a name** is the level of sand: 1, all on the left, to 4, all on the right.
- **The spindle is behind the neck, not under it**: both had to be hit, and there is room for one.
- 118 by 69, and 124 with its hinges out, for 110 by 70 asked.
