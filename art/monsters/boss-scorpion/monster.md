# The Scorpion

![The Scorpion](concept.png)

## Idea

Melt the sand its sting is stuck in.

## Inspiration

Nature. Eight legs, two claws, a tail of five links and a sting: true to the animal. No tale, no star sign, no god (the Egyptian Serket has one for her emblem: nothing of her here). **Ours**: a sting caught in glass, a body that turns round it.

## Fight

As in `target/design/bosses7.md`. In short:

- **Weak points**: the sting, **blue**; the second and the fourth link of its tail, **green**; its belly, **red**, when it is held and pulls itself up.
- **Without its colors**: thin lines on the sting, three bars on a joint, two wide bars on the belly.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it, turn it round it. It is written in each file as well. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side, dark cells of the shell counted as solid.

**Dark shells**: made of `o`, solid dark cells, inside a white edge, `#`, as the Magnetic Mountain is. The edge must stay whole: it is what one sees on dark ground, the dark is what one sees on pale sand; and it keeps the dark cells from being taken for a colored part.

![Body](shape.png) ![Claws open](shape-claws.png) ![Held](shape-held.png) ![Link](shape-link.png) ![Joint](shape-joint.png) ![Sting](shape-sting.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 86 by 65 | (43, 32) | the body; nothing to hit |
| `shape-claws` | 92 by 65 | (46, 32) | claws wide open, before they shut |
| `shape-held` | 84 by 65 | (42, 32) | it pulls itself up. `r` (27, 31, 57, 51), 30 by 20: front 100 % |
| `shape-link` | 14 by 16 | (7, 8) | a link, root behind |
| `shape-joint` | 20 by 19 | (10, 10) | `g`, all of it, 20 by 19 |
| `shape-sting` | 18 by 28 | (9, 9) | `b` (0, 0, 18, 17), the barb in front; open on all sides but where the barb is |

- **The tail is in links, each its own file**, laid over the body. Cells from the point of the body, and the way the front of the piece looks (0 is downward):
  - *tail up*: link (-1, -27), joint (-3, -39), link (-1, -51), joint (8, -59), link (19, -56), sting (25, -45); each looks at the next, the sting at -24 degrees;
  - *strike*: link (3, -24), joint (7, -12), link (10, 0), joint (11, 12), link (10, 24), sting (8, 38);
  - *held*: link (0, -29), joint (-1, -42), link (1, -55), joint (-1, -68), link (1, -81), sting (0, -93), turned right round, its barb away from the body. **It turns round the sting**: 93 cells from the point of the body.
- **Held, its tail is behind it**, not over its back: it has turned to pull. Else the tail would hide the belly. So: strike, then half a turn round the sting, as it pulls.
- `shape` is 86 by 65; 92 by 65 with its claws open.
