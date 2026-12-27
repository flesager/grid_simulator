# The Fox of the Northern Lights

![The Fox of the Northern Lights](concept.png)

## Idea

She sweeps the lights up with her tail. On ice she cannot turn.

## Inspiration

Finland: the northern lights are *revontulet*, fox fires; a fox runs over the fells, and her tail sweeps up snow, or strikes sparks. The word is old and sure; **the tale is told in many versions, and I found no early source for it**, only retellings; some scholars take the word to have meant spells, not foxes. So: "told in Finland", no more. Ours: the tail in two rings, the light as a curtain behind her, the fall on the ice.

## Fight

As in `target/design/bosses6.md`. In short:

- **Weak points**: the tip of her tail, **blue**, then its other ring, **green**, both from behind; her flank, **red**, only when she lies on her side.
- **Without its colors**: the tip is a flame of points, the ring has long locks; the flank is the only large part, and only there when she is down.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side.

![Running](shape.png) ![Fallen](shape-side.png)

| | Letter | `shape.txt`, running, 32 by 78 | `shape-side.txt`, on her side, 42 by 83 | Role |
|---|---|---|---|---|
| coat | `#` | all the rest | all the rest | armor |
| tip | `b` | (4, 0, 28, 22), 24 by 22: open behind and on both sides | (8, 0, 32, 24) | limb |
| ring | `g` | (5, 20, 27, 38), 22 by 17: sides 88 %, behind once the tip is gone | (13, 17, 36, 38) | limb |
| flank | `r` | (11, 39, 22, 57), 10 by 17, **shut in** | (17, 39, 42, 65), 25 by 25: right side 96 %, a little behind | core |

Same names, same order in both files (coat, tip, ring, flank). Point: (16, 44) and (29, 51).

- **From one to the other**: she tumbles round that point; what the tail has lost stays lost. A white collar keeps head and tail together once the ring is gone.
- **Her legs are to the left** on her side: the flank lies open to the *right* of who looks from above. Mirror it when she slides the other way, so that the flank is on the side of the room, not of the wall.
- **Longer than asked** (76 by 30): the tail is 38 long, or the green ring would have been under 18.
