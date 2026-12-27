# The Giant without a Heart

![The Giant without a Heart](concept.png)

## Idea

His heart is on the isle, in the egg, in the duck, in the well. And your bridge is his bridge too.

## Inspiration

Norway: *The Giant who had no Heart in his Body* (Asbjornsen and Moe; Dasent's English, read again for this card): "Far, far away in a lake lies an island; on that island stands a church; in that church is a well; in that well swims a duck; in that duck there is an egg, and in that egg there lies my heart." So `bosses6.md` is right. In the tale the egg falls into the well, and a salmon fetches it; the giant bursts when it is squeezed. **Ours**: the hole one sees through him, the bridge of ice, the well that turns its mouth away; no church is drawn.

## Fight

As in `target/design/bosses6.md`. In short:

- **Weak points**: none on him. In the well: the duck, **green**; the egg, **blue**; the heart, **red**.
- **Without their colors**: a duck, an egg with specks, a heart: three outlines.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side.

![The giant](shape.png) ![On his knees](shape-knees.png) ![The duck](shape-well-duck.png) ![The egg](shape-well-egg.png) ![The heart](shape-well-heart.png)

**Two bodies, in separate files**: the giant (`shape.txt`, `-knees`) and the well with what is in it (`-well-duck`, `-well-egg`, `-well-heart`); `-well`, empty, for the second isle; `-duck`, the duck that flies, cell for cell the one of the well.

| File | Size | Colored part | Point |
|---|---|---|---|
| `shape` | 104 by 83 | none; all `#` | (52, 42), the middle of his back |
| `shape-knees` | 92 by 91 | none | (46, 47) |
| `shape-well` | 50 by 44 | none | (25, 27), the middle of the well |
| `shape-well-duck` | 50 by 45 | `g` (11, 15, 39, 39), 28 by 24: front 43 %, the rest of the front is its white bill | (25, 27) |
| `shape-well-egg` | 50 by 44 | `b` (16, 16, 34, 36), 18 by 20: front 100 % | (25, 27) |
| `shape-well-heart` | 50 by 44 | `r` (10, 15, 40, 41), 30 by 26: front 67 % | (25, 27) |
| `shape-duck` | 28 by 30 | `g` (0, 0, 28, 24): open all round | (14, 12) |

- **Order in the well**: well, then what is in it (duck: then its bill, that hangs on it, (19, 36, 31, 45)).
- **The mouth is the front, downward**: turn the well so that it looks away from the bank. The mouth is 20 cells wide at its narrowest.
- **The well is 50 across, not 44**: a heart of 28 by 26 needs 32 inside. The ground is empty between the stones and what they hold; they are not joined in the file, which `drawing.rs` takes.
- **The hole in his chest is empty**: one sees the ground, and a shot fired from above him would fall through; from the ground, he is shut all round.
