# The Wild Hunt

![The Wild Hunt](concept.png)

## Idea

Stay in the middle of the road.

## Inspiration

All of Europe: horses and hounds that go over on nights of storm. **The advice is real, and older than the tale books**: in Lower Saxony a voice calls to the traveler "*In the middle of the road! In the middle of the road!*", and "the rough huntsman spares only those who stay in the middle of the road" (Colshorn, *Märchen und Sagen aus Hannover*, 1854). To add to `bosses8.md`: other tales say otherwise. In Bohemia one lies down with one's face to the ground (Grohmann, 1863), in the Netherlands one draws a circle round oneself (Thorpe, 1852). And the tales do name leaders; *ours has none*: no rider, no skull, no name. The horses are drawn from the animal, seen from above. **Ours**: brands that face the road.

## Fight

As in `target/design/bosses8.md`. In short:

- **Weak points**: the brand on the haunch of each horse, **blue**, **green** or **red**.
- *On the road one is between them, and every brand faces it*: put the files with the brand on the right on the left of the road, the `-left` ones on its right (for horses that come downward).
- The hounds run down the ruts: white, nothing to hit.

## Letters and colors

- `b`, `g`, `r` the brand; `#` the edge of the coat, mane, tail, scar round the brand; `o` the dark coat. The hounds are all `#`: dark horses are to be hit, pale hounds to be avoided.
- **Without color**, as in all this chapter: blue, thin lines; green, three bars; red, two wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 50.

![Blue](shape.png) ![Green](shape-green.png) ![Red](shape-red.png) ![Its mirror](shape-red-left.png) ![Hound](shape-hound.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 32 by 64 | (16, 33) | brand on the right of the drawing. `b` (13, 18, 29, 34), 16 by 16: open to its side, 94 % |
| `shape-green` | 32 by 64 | (16, 33) | `g` (10, 15, 29, 36), 19 by 21: 81 % |
| `shape-red` | 32 by 64 | (16, 33) | `r` (9, 14, 30, 40), 21 by 26: 69 % |
| `shape-left` | 32 by 64 | (16, 33) | the mirror of `shape` |
| `shape-green-left` | 32 by 64 | (16, 33) | mirror |
| `shape-red-left` | 32 by 64 | (16, 33) | mirror |
| `shape-hound` | 17 by 38 | (8, 17) | a hound; a body of its own |

## Joints and centers

- Each horse, each hound is a body of its own, turned round its point: the middle of the back. The nose is 30 cells in front of it, the tail 33 behind.
- **Two abreast**: 34 cells between two points; one behind the other: 66. Beside a road 42 wide, the points of the inner row are 37 from its middle: the brands come up to its edge.
- **From behind** the tail and the haunches hide most of the brand (0 to 10 % open straight behind): one hits it from the side, or aslant as they leave.

## To integrate it

- It has: a rank with a gap (`rank.rs`), gallop, runs. `MIRRORED` poses give the `-left` files for nothing.
- It lacks: the gap that moves with a road. A light bob, one cell forward and back, would make the gallop: no second pose was drawn.
- 64 by 32 with legs, mane and tail, in place of 46 by 22: the body without them is 46 by 20. A red brand of 26 by 21 does not fit on less.
- bosses8 has the rumps show the color as they leave; the brand is on the haunch for that, but it shows aslant only. If that is too little, let them leave at an angle.
