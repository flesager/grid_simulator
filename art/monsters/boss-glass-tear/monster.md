# The Glass Tear

![The Glass Tear](concept.png)

## Idea

Its head is unbreakable; one nip at the tail and it all bursts.

## Inspiration

*Prince Rupert's drops*: true, and **older than Prince Rupert**. He brought them to England in 1660, and Hooke wrote of them in his *Micrographia* (1665); they are told of in Mecklenburg, in the north of Germany, as early as 1625. The head stands the blow of a hammer; the tail nipped, a crack runs up it at more than a kilometer a second, and all is powder. `bosses7.md` is right. **Ours**: that it runs, the colored tips, the crack one can see run. Two bubbles in the glass look like eyes: they are bubbles.

## Fight

As in `target/design/bosses7.md`. In short:

- **Weak point**: the end of its tail, and no other.
- **Without its colors**: three outlines: blue, a hook with thin lines; green, a twist with three bars; red, a drop with two wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it, turn it round it. It is written in each file as well. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side, dark cells of the shell counted as solid.

**Dark shells**: made of `o`, solid dark cells, inside a white edge, `#`, as the Magnetic Mountain is. The edge must stay whole: it is what one sees on dark ground, the dark is what one sees on pale sand; and it keeps the dark cells from being taken for a colored part.

![Head](shape.png) ![Cracked](shape-head-cracked.png) ![Link](shape-link.png) ![Cracked](shape-link-cracked.png) ![Thin](shape-link-thin.png) ![Thinner](shape-link-thinner.png) ![Blue tip](shape-tip.png) ![Green tip](shape-tip-green.png) ![Red tip](shape-tip-red.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 42 by 48 | (21, 27) | the head, round end in front; the middle of the round |
| `shape-head-cracked` | 42 by 48 | (21, 27) | the same, cracked |
| `shape-link` | 14 by 16 | (7, 8) | 12 across: links 1 to 3 from the head |
| `shape-link-cracked` | 14 by 16 | (7, 8) | the crack has reached it |
| `shape-link-thin` | 12 by 16 | (6, 8) | 10 across: links 4 and 5 |
| `shape-link-thin-cracked` | 12 by 16 | (6, 8) |  |
| `shape-link-thinner` | 10 by 16 | (5, 8) | 8 across: links 6 and 7 |
| `shape-link-thinner-cracked` | 10 by 16 | (5, 8) |  |
| `shape-tip` | 18 by 22 | (10, 12) | `b`, 18 by 22 |
| `shape-tip-green` | 20 by 28 | (10, 16) | `g`, 20 by 28 |
| `shape-tip-red` | 24 by 24 | (12, 12) | `r`, 24 by 24 |

- **The chain**: links 12 cells apart, the first 30 from the point of the head, seven of them; the tip 120 from it. Each holds by its front, downward.
- **The head** is 42 across, all armor: dark glass, a bright edge, glints.
- **The crack**: swap a link for its cracked file, one after the other from the tip, then the head.
