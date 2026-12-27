# The Blasted Oak

![The Blasted Oak](concept.png)

## Idea

Rain to its roots, then call the bolt.

## Inspiration

The countryside. The saying is real: in the south of England, "*Beware the oak, it draws the stroke*". Two things to correct in `bosses8.md`: it is not found all over Europe in those words, and elsewhere the oak was on the contrary advised as a shelter. That oaks are struck more than most trees is said by foresters as well (tall, alone, and old enough to have met many storms); bark blown off the trunk is what a strike does. Shape from old hollow oaks as they stand, seen from above. **Ours**: a trunk torn open like a mouth, the burls in its forks. No face, no walking tree.

## Fight

As in `target/design/bosses8.md`. In short:

- **Weak points**: two burls, **blue**; then the heartwood, **red**.
- Struck, or by itself after its acorns, the bark flies open: `shape-open`, all bare. Else `shape`: a sliver of each shows between the lips of bark, and says where.

## Letters and colors

- `b` the burls, `r` the heartwood, `#` edges, splinters, rings of torn wood, leaves; `o` bark. The hollow round the heart is **empty** (`.`): waves turn in there.
- **Without color**, as in all this chapter: blue, thin lines; green, three bars; red, two wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 50.

![Bark shut](shape.png) ![Bark open](shape-open.png) ![Roots on a gutter](shape-roots.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 115 by 92 | (57, 50) | bark shut, nothing to hit. The slivers: `r` (55, 41, 59, 61) and a bit below, `b` in (14, 68, 20, 86) and (94, 68, 100, 86) |
| `shape-open` | 115 by 92 | (57, 50) | bark open. `b` left (8, 68, 26, 86), `b` right (88, 68, 107, 86): front 89 and 79 %; `r` (44, 41, 70, 65), 26 by 24: front 100 % |
| `shape-roots` | 51 by 41 | (25, 22) | its roots let out over the end of a gutter, in stage 3; the tree upward. A body of its own, nothing to hit |

## Joints and centers

- Planted: it never turns. Its point is the middle of the trunk, 57 cells from the left edge, 50 from the top.
- **The roots that drink**: the outer ones on the left end 52 cells from the point, level with it, and as far on the right: *a gutter comes up to there*, 5 cells in front of the line of the point.
- `shape-roots` covers the last 6 to 7 blocks of a gutter: turn it so that its top looks at the trunk, its point on the middle of the gutter, 24 cells beyond the end of the roots.
- The heart in `shape-open` is a piece apart, held by nothing: the void round it is meant.

## To integrate it

- It has: planted, strikes, lanes, rings of shots.
- It lacks: the ground of storm and the body that is struck. Splinters flying as the bark opens would help: the change of drawing alone is quick.
- 115 by 92 in place of 100 by 90, for the leaves and the tips of the roots; the body itself is 104 across.
