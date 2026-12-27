# The Mirage

![The Mirage](concept.png)

## Idea

What is real stops a wave.

## Inspiration

Travelers' tales of water where there is none. The *Fata Morgana* is the fairy Morgan, in Italian: the name was given to mirages of the Strait of Messina, between Calabria and Sicily. **To correct**: that one is another thing, castles and ships that hang over a cold sea; the water in the desert comes of hot ground, and shows below, not above. So: "in Sicily another mirage is called the Fata Morgana". **Ours**: an oasis that walks, the feet of palms as hearts. No fairy is drawn.

## Fight

As in `target/design/bosses7.md`. In short:

- **Weak points**: the swollen feet of three palms, all in front: **blue** on the left, **red** in the middle, **green** on the right.
- **Without its colors**: five thin lines, two wide bars, three bars.
- **The true one**: its shade lies on the sand, and rings break on it. The false ones are the same, cell for cell: no shade, and rings go through.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it, turn it round it. It is written in each file as well. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side, dark cells of the shell counted as solid.

**Dark shells**: made of `o`, solid dark cells, inside a white edge, `#`, as the Magnetic Mountain is. The edge must stay whole: it is what one sees on dark ground, the dark is what one sees on pale sand; and it keeps the dark cells from being taken for a colored part.

![The oasis](shape.png) ![Faded](shape-faded.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 78 by 67 | (38, 36) | `b` (4, 44, 19, 60), 15 by 16; `g` (55, 42, 74, 61), 19 by 19; `r` (26, 45, 50, 67), 24 by 22: front 100 % for all three |
| `shape-faded` | 81 by 66 | (40, 36) | as they change places: rows slide, one in four is gone |

- **Its shade is not in the file**: draw the same outline in the darkest color, 7 cells to the right and 7 in front, *under* the body, with a hard edge, for the true one only. The ground must be paler than the shade: on black it would be lost. **The room's floor has to be the pale sand of the White Pan**, or the sign is gone.
- **Do not make the false ones paler in the game** for longer than the change: in the concept they are, to be told apart on paper.
- The body does not turn: it walks front downward.
