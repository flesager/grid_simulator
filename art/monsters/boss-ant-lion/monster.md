# The Ant Lion

![The Ant Lion](concept.png)

## Idea

Open a window in its wall, then strike through it.

## Inspiration

Nature: the larva of the antlion digs a pit in dry sand, waits at the bottom with its two toothed jaws open, and flings sand at what slips in. Known to all, no tale used. **Ours**: the ring that is a wall, the two humps, the window of glass.

## Fight

As in `target/design/bosses7.md`. In short:

- **Weak points**: two humps, **green**, one on each flank; then its belly, **red**, once the shell has split.
- **Without its colors**: three bars on each hump, two wide bars on the belly.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it, turn it round it. It is written in each file as well. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side, dark cells of the shell counted as solid.

**Dark shells**: made of `o`, solid dark cells, inside a white edge, `#`, as the Magnetic Mountain is. The edge must stay whole: it is what one sees on dark ground, the dark is what one sees on pale sand; and it keeps the dark cells from being taken for a colored part.

![Jaws shut](shape.png) ![Jaws open](shape-open.png) ![Its belly](shape-belly.png) ![Its belly, jaws open](shape-belly-open.png) ![It digs](shape-digs.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 54 by 53 | (27, 24) | jaws nearly shut. `g` left (0, 12, 19, 30), right (35, 12, 54, 30): front 74 %, their own side 100 % |
| `shape-open` | 54 by 52 | (27, 24) | jaws wide. The same humps: front 53 % |
| `shape-belly` | 52 by 52 | (26, 23) | humps gone, jaws nearly shut. `r` (7, 8, 45, 30), 38 by 22: front 32 %, sides 64 % |
| `shape-belly-open` | 52 by 51 | (26, 23) | the same, jaws wide: front 11 %, sides 55 % |
| `shape-digs` | 48 by 30 | (24, 18) | only its back shows; nothing to hit |

- **Green, not blue** as in `bosses7.md`: blue breaks glass that is still hot, so blue humps behind a fresh window punished the right gesture.
- **Order**: left hump, shell, right hump; belly files: belly, shell. Humps and belly are never in the same file.
- **The hole is 54 across, the body 54 by 53**: it fills it. Drawn 53 long in place of 46, or its jaws, asked 26, would have been lost under the head.
- **The belly is 38 wide, not 26**: from the window the head and the jaws hide 26 cells of it. When its jaws are stuck, the side is open.
