# The Simoom

![The Simoom](concept.png)

## Idea

Build a shelter, then heat what flies.

## Inspiration

*Simoom*: from the Arabic *samum*, of a root that means "to poison": a hot dry wind, thick with sand, of Arabia and the Sahara; old books say that it goes in circles. `bosses7.md` is right on the word. To know: the same word also names, in the Koran, a scorching wind or fire. **Ours is only the weather**: no face, no jinn, no demon, no fire. The things it holds are of our own city.

## Fight

As in `target/design/bosses7.md`. In short:

- **Weak points**: three lost things that go round its middle: a bottle, **blue**; a jar, **green**; a copper pot, **red**.
- **Without its colors**: three outlines; thin lines, zigzags, wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it, turn it round it. It is written in each file as well. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side, dark cells of the shell counted as solid.

**Dark shells**: made of `o`, solid dark cells, inside a white edge, `#`, as the Magnetic Mountain is. The edge must stay whole: it is what one sees on dark ground, the dark is what one sees on pale sand; and it keeps the dark cells from being taken for a colored part.

![The whirl](shape.png) ![Thin](shape-thin.png) ![A tatter](shape-tatter-1.png) ![Bottle](shape-bottle.png) ![Jar](shape-jar.png) ![Copper pot](shape-kettle.png) ![Door](shape-door.png) ![Sandal](shape-sandal.png) ![Pot](shape-pot.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 94 by 97 | (50, 47) | the whirl, its three tatters together, as they start |
| `shape-thin` | 62 by 64 | (33, 31) | heated, or spent |
| `shape-tatter-1` | 59 by 62 | (19, 12) | one tatter alone |
| `shape-tatter-2` | 53 by 66 | (50, 36) |  |
| `shape-tatter-3` | 65 by 45 | (21, 47) |  |
| `shape-bottle` | 18 by 17 | (9, 9) | `b`, 18 by 17 |
| `shape-jar` | 24 by 20 | (12, 10) | `g`, 22 by 20, its handles white |
| `shape-kettle` | 36 by 25 | (18, 13) | `r`, 28 by 25, its ears white |
| `shape-door` | 16 by 21 | (8, 11) | only thrown |
| `shape-sandal` | 10 by 20 | (5, 10) | only thrown |
| `shape-pot` | 16 by 18 | (8, 9) | only thrown |

- **Three tatters, each its own file, on the same point**: turn each at its own pace, 1.0, 0.85 and 1.2 for instance: the outline is never twice the same. *They turn clockwise*: their torn ends trail.
- **The things ride at 30 cells from the point**, in the gaps: at -20, 100 and 218 degrees, 0 to the right, clockwise. They keep upright: they do not turn with it.
- **Its sand is drawn as a shell** (`o`, `#`): it smothers, it does not reflect.
