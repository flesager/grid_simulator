# The World Serpent

![The World Serpent](concept.png)

## Idea

The ice is your window and your floor: mend it.

## Inspiration

The *Edda*: Jormungand, child of Loki, thrown into the sea, so long that it lies round all lands and bites its own tail; Thor fished for it with the head of an ox (*Gylfaginning*, *Hymiskvida*). `bosses6.md` is right. **Ours**: the head, flat and broad like that of a ling or a burbot, with barbels and a fringe of gills, and two half jaws that swing apart as a snake's do; no horn, no wing, no mane, no rune: it is no dragon.

## Fight

As in `target/design/bosses6.md`. In short:

- **Weak points**: the ridges, **blue, green, red**, open on both sides while a coil is up; the throat, **red**, from in front.
- **Without their colors**: blue, one line along the back, its fins ragged; green, bars across; red, two rings.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side.

![Head](shape.png) ![Mouth open](shape-open.png) ![Coil](shape-coil.png) ![Blue](shape-ridge.png) ![Green](shape-ridge-green.png) ![Red](shape-ridge-red.png) ![Tail](shape-tail.png)

One file for each link, all drawn the way they swim, downward.

| File | Size | Colored part | Point, the middle of the link |
|---|---|---|---|
| `shape`, the head | 50 by 45 | none | (25, 20) |
| `shape-open` | 50 by 44 | `r` (10, 20, 40, 40), 30 by 20: front 93 % | (25, 23) |
| `shape-coil` | 42 by 30 | none | (21, 15) |
| `shape-ridge` | 50 by 30 | `b` (0, 2, 50, 27): sides 100 %, 24 long | (25, 15) |
| `shape-ridge-green` | 42 by 30 | `g` (0, 3, 42, 27): sides 100 %, 23 long | (21, 15) |
| `shape-ridge-red` | 42 by 30 | `r` (0, 3, 42, 27): sides 100 %, 24 long | (21, 15) |
| `shape-tail` | 32 by 46 | none | (16, 32) |

- **The chain**: points 24 cells apart, each link over the one behind it; 6 cells lie one over the other. From the head to the first coil 26, from the last coil to the tail 22.
- **The ridge goes over the whole width**, not 22 by 20 as in the table: with white scales on both sides nothing could reach it. In front and behind, the next coils shut it.
- **It bites its tail** in stage 3: `-open`, with the tail's tip on (25, 34) of the head. The throat is then shut in front by the tail: leave the tail out of the way of shots, or let it be hit past it, as the rules want it bare on the inside.
