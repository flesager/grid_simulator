# The Glassblower

![The Glassblower](concept.png)

## Idea

Break the bell while it glows, or go through it with its own color.

## Inspiration

The craft: a blowpipe, a gob at its end, an apron, strips of cloth against the heat. No tale is copied. **Ours**: *no face*: the iron mask of who looks into furnaces all his life, a slit where the fire shows, a mouth hole for the pipe, two leather bellows for cheeks, that swell as he blows. So he is of no people and of no time. No turban, no costume.

## Fight

As in `target/design/bosses7.md`. In short:

- **Weak points**: the mouth end of his pipe, **green**; then two hearts, the hot one, **red**, on the left, the cold one, **blue**, on the right.
- **Without its colors**: three bars; two wide bars; thin lines upright.
- **Bells**: red, wide bars; blue, thin lines; clear, slanted glints in pairs; the last, half and half, a white seam.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it, turn it round it. It is written in each file as well. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side, dark cells of the shell counted as solid.

**Dark shells**: made of `o`, solid dark cells, inside a white edge, `#`, as the Magnetic Mountain is. The edge must stay whole: it is what one sees on dark ground, the dark is what one sees on pale sand; and it keeps the dark cells from being taken for a colored part.

![He blows](shape.png) ![Pipe up](shape-up.png) ![In his hands](shape-hands.png) ![Out of breath](shape-breath.png) ![Clear bell](shape-bell.png) ![Red](shape-bell-red.png) ![Blue](shape-bell-blue.png) ![The last](shape-bell-two.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 82 by 94 | (41, 30) | pipe down, he blows. `g` (31, 40, 51, 58), 20 by 18: left 33 %, front 20 %, the pipe, his hand and his arm before it |
| `shape-up` | 96 by 63 | (41, 30) | pipe over his shoulder, before he swings. `g` (52, 39, 73, 60): front and right 71 % |
| `shape-hands` | 78 by 60 | (39, 30) | no pipe, he blows in his hands. `r` (8, 29, 31, 53), 23 by 24: front 83 %; `b` (48, 30, 68, 53), 20 by 23: front 85 % |
| `shape-breath` | 78 by 58 | (39, 28) | out of breath, or stunned: `r` (8, 27, 32, 51), front 62 %; `b` (48, 28, 68, 51), front 75 % |
| `shape-pipe` | 20 by 65 | (10, 34) | the pipe, when he drops it |
| `shape-bell` | 90 by 90 | (45, 45) | clear, 90 across, 6 thick, empty inside |
| `shape-bell-red` | 90 by 90 | (45, 45) | `r` are its bars, not a target |
| `shape-bell-blue` | 90 by 90 | (45, 45) | `b` are its lines, not a target |
| `shape-bell-two` | 90 by 90 | (45, 45) | red on the left, blue on the right, over the hearts of the same color |
| `shape-bell-small` | 60 by 60 | (30, 30) | the one he blows over the player, 60 across |

- **Order**: `shape` and `-up`: shell and pipe; `-hands` and `-breath`: hot heart, cold heart, shell. Name them so, `in_order`.
- **He turns round the point**, under his mask; the bell round the same.
- **In his bell** he is 78 wide, just the inside of it. *With his pipe he is not*: it sticks out by 19 cells in front, through the glass. Draw the bell under the pipe.
- **16 cells of shell between the two hearts**, 38 from middle to middle: each stands behind its own half of the last bell.
- **His cheeks** are flat in `-up` and `-breath`, full in the two others: that is the warning of a breath.
