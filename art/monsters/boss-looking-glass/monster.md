# The Looking Glass

![The Looking Glass](concept.png)

## Idea

Fire where your image sees its back.

## Inspiration

Folklore of the mirror: one's likeness in it is one's soul, or somebody; so mirrors were covered or turned to the wall after a death, in Germany, Belgium, Ireland and elsewhere (Frazer, *The Golden Bough*, on the soul in the reflection). "Older than any book" is more than one can show: *an old belief* is enough. The frame is a carved one with scrolls, of no particular model. **Ours**: a mirror that stands across a mirror; a pane as narrow as an eye, that looks back; cupboard doors in its back. The story of a girl who goes through a looking glass (1871, free to use) is left alone: no girl, no chess, nobody goes through.

## Fight

As in `target/design/bosses9.md`. In short:

- **Weak points**, all behind its two leaves: **blue**, **green**, then the lock, **red**, with its keyhole.
- A leaf ajar is hinged *in the middle*, and lies along the line of 45 degrees: it is a funnel for the image that stands on that side, and a shield against all others.
- Its eye is on this side, and reflects. *As it swings at the end of a slide, turn the whole body: its back comes to this side.*

## Letters and colors

- `b`, `g`, `r` what is behind the leaves; `m` the pane; `#` edges, leaves, hinge; `o` carved wood, dark glass.
- **Without color**, as in the last chapter: blue, thin lines; green, three bars; red, two wide bars. **Shut**, what is to come is told by small studs in a pale plate, out of reach: one for blue, three for green, two for red. Here the studs are cut-outs in the leaves.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 60.

![Shut](shape.png) ![Left leaf ajar](shape-left.png) ![A leaf fallen](shape-green-fallen.png) ![The lock](shape-red-right.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 118 by 78 | (59, 55) | both leaves shut: nothing to hit |
| `shape-left` | 118 by 78 | (59, 55) | left leaf ajar. `b` (49, 39, 69, 56), 20 by 17: **at 45 degrees from behind on the left, 75 %**; from flatter, 30 degrees, 35 to 60 %; from steeper, 60 degrees, 21 % at most; straight behind and from this side of the glass, 0 |
| `shape-right` | 118 by 78 | (59, 55) | its mirror: at 45 degrees from behind on the right |
| `shape-fallen` | 118 by 78 | (59, 55) | a leaf has fallen: the same part, behind 100 %, aslant 88 % or more |
| `shape-green` | 118 by 78 | (59, 55) | both leaves shut: nothing to hit |
| `shape-green-left` | 118 by 78 | (59, 55) | left leaf ajar. `g` (47, 36, 70, 58), 23 by 22: **at 45 degrees from behind on the left, 71 %**; from flatter, 30 degrees, 35 to 60 %; from steeper, 60 degrees, 21 % at most; straight behind and from this side of the glass, 0 |
| `shape-green-right` | 118 by 78 | (59, 55) | its mirror: at 45 degrees from behind on the right |
| `shape-green-fallen` | 118 by 78 | (59, 55) | a leaf has fallen: the same part, behind 100 %, aslant 88 % or more |
| `shape-red` | 118 by 78 | (59, 55) | both leaves shut: nothing to hit |
| `shape-red-left` | 118 by 78 | (59, 55) | left leaf ajar. `r` (44, 34, 74, 58), 30 by 24: **at 45 degrees from behind on the left, 61 %**; from flatter, 30 degrees, 35 to 60 %; from steeper, 60 degrees, 21 % at most; straight behind and from this side of the glass, 0 |
| `shape-red-right` | 118 by 78 | (59, 55) | its mirror: at 45 degrees from behind on the right |
| `shape-red-fallen` | 118 by 78 | (59, 55) | a leaf has fallen: the same part, behind 100 %, aslant 88 % or more |
| `shape-leaf` | 41 by 8 | (21, 4) | the leaf that fell, on the floor; no body |
| `shape-splinter` | 6 by 13 | (3, 7) | a splinter, its point to the front |

## Joints and centers

- One body; **its point is on the line of the great glass**. Before it 23 cells, behind it 28, or 55 where a leaf stands open.
- The hinge is 24 cells behind the point. The middle of the part in its back is 7 to 9 cells behind it.
- To hit the middle of it at 45 degrees, one stands *8 cells farther from the glass than aside* of the body's middle; the image does the same beyond.

## To integrate it

- It has: slides along a wall, lanes, fans.
- It lacks: the glass across the room, the image that fires, its delay when the glass is cracked.
- 118 by 51 shut, in place of 116 by 40: a red lock of 22 does not fit behind a face in 40. With a leaf open, 78 deep: *the leaf must not wound the image, nor push it*.
- The glint that runs down the face before a lane, and the lean before a slide, are left to the game: a pale line over the pane, 24 cells either side of its middle; a turn of some 4 degrees.
- The great glass is not part of the shape. It should stop at the scrolls: drawn over the body, it would cut it in two.
