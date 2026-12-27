# The Magic Lantern

![The Magic Lantern](concept.png)

## Idea

Look at the slide, not at the heart.

## Inspiration

The magic lantern is of the **17th century**: the oldest drawings known are by Huygens, 1659 (a skeleton that takes off its skull); Walgensten showed it for money in the 1660s. Pictures of Death and of hell were its fashion already then ("I experienced hell", a visitor writes in 1672). **The crowds that scream are later**: Robertson's *Fantasmagorie*, Paris, 1797. `bosses7.md` puts both in the 17th century. **Ours**: three hearts behind three mouths, the slide as a lock.

## Fight

As in `target/design/bosses7.md`. In short:

- **Weak points**: three hearts, **blue**, **green**, **red**, each open in front, behind the slide.
- **Without its colors**: blue, five thin lines; green, bars that arch, a pointed top; red, three wide bars.
- **Panes**: red, *three wide bars*; blue, *nine thin lines*; clear, two pairs of slanted glints.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it, turn it round it. It is written in each file as well. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side, dark cells of the shell counted as solid.

**Dark shells**: made of `o`, solid dark cells, inside a white edge, `#`, as the Magnetic Mountain is. The edge must stay whole: it is what one sees on dark ground, the dark is what one sees on pale sand; and it keeps the dark cells from being taken for a colored part.

![The lantern](shape.png) ![Red pane](shape-pane-red.png) ![Blue pane](shape-pane-blue.png) ![Clear pane](shape-pane-clear.png) ![The horse](shape-horse.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 130 by 65 | (65, 44) | the lantern. `b` (11, 42, 31, 61), 20 by 19; `g` (54, 39, 76, 61), 22 by 22; `r` (95, 40, 123, 61), 28 by 21: front 100 %, nothing else open |
| `shape-pane-red` | 40 by 6 | (20, 3) | a pane, 40 by 6: `r` are its bars, not a target |
| `shape-pane-blue` | 40 by 6 | (20, 3) | `b` are its lines, not a target |
| `shape-pane-clear` | 40 by 6 | (20, 3) |  |
| `shape-horse` | 42 by 31 | (21, 16) | the picture that runs, seen from the side; to the right: mirror it for the left |

- **Panes before the mouths**: their middles at -44, 0 and 44 from the point across, 24 in front of it, one cell clear of the rails. Two more wait outside, at -88 and 88.
- **The mouths are empty** round the hearts: waves turn in there.
- **It does not turn**: planted, its back to the wall. 65 deep with its chimney, 50 without.
