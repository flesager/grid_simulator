# The Leshy

![The Leshy](concept.png)

## Idea

Take him a light out of his wood.

## Inspiration

The East Slavic master of the forest. Checked in the *Great Russian Encyclopedia* and in S. Y. Neklyudov: **his height follows what stands round him**, from the highest fir down to a blade of grass; he laughs, claps, whistles, leads people in circles. The cure is right: *clothes inside out, and the left shoe on the right foot*. His own shoes are said to be on the wrong feet as well. Told today as a spirit of tales; what I read names no living cult, but I made no search of its own for one. His face is "white as birch bark" in several tellings: **that is ours**, a piece of bark with two eyes of unequal size, on a mound of moss, boughs on it that no deer ever had. *Not ours, on purpose*: a deer's skull for a head, roots that crawl, ravens and wolves, which a known game gave him.

## Fight

As in `target/design/bosses10.md`. In short:

- **Tall** (`shape`): bark over the lichen, his beard plaited into his coat, a shut chest. Nothing to hit.
- **He throws**: one arm up, the next part bare in front: the lichen under the raised arm, the beard let down, or the coal.
- **He laughs**, his hands on his sides.
- **Small** (`shape-small`, `shape-small-blows`): a stump with a face, and three parts round it. *The coal looks behind him, the lichen to one side, the beard to the other.* The front is his face, and the light: from there one hits little.
- *What is broken is a dark hole*, at the same place, tall and small.
- **Stage 3**: the lantern on an antler, `shape-lantern`, `shape-laughs-lantern`. Put down, he is `shape-red` again.

## Level

75, the middle of the wood, large: the lantern *left behind*, after the lantern taken.

## Letters and colors

- `b` lichen, `g` beard, `r` coal; `#` edges, bark of his face, antlers; `o` moss, arms, holes, and the lantern's cage.
- **Without color**, as in the last chapters: blue, thin lines; green, three bars; red, two wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![Tall](shape.png) ![Stage 3](shape-red.png) ![He laughs](shape-laughs.png) ![With the lantern](shape-lantern.png) ![His lichen](shape-throws.png) ![His beard](shape-throws-green.png) ![The coal](shape-throws-red.png) ![Small](shape-small.png) ![He blows](shape-small-blows.png) ![Stage 3, small](shape-small-red.png) ![The pine](shape-pine.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 108 by 92 | (55, 51) | tall, walking; stage 1 |
| `shape-green` | 108 by 92 | (55, 51) | stage 2, a hole for the lichen |
| `shape-red` | 108 by 92 | (55, 51) | stage 3, two holes |
| `shape-laughs` | 108 by 92 | (55, 51) | tall, holding his sides |
| `shape-laughs-green` | 108 by 92 | (55, 51) | stage 2 |
| `shape-laughs-red` | 108 by 92 | (55, 51) | stage 3 |
| `shape-lantern` | 108 by 92 | (55, 51) | stage 3, the lantern on an antler |
| `shape-laughs-lantern` | 108 by 92 | (55, 51) | the same, laughing |
| `shape-throws` | 108 by 92 | (55, 51) | one arm up: the lichen. `b` (17, 53, 41, 73), 24 by 20: front 54 %, front left 79 %, left 80 %, behind left 28 % |
| `shape-throws-green` | 108 by 92 | (55, 51) | his beard. `g` (39, 65, 70, 90), 31 by 25: front right 71 %, front 77 %, front left 69 % |
| `shape-throws-red` | 108 by 92 | (55, 51) | the coal. `r` (39, 64, 72, 87), 33 by 23: front right 68 %, front 82 %, front left 73 % |
| `shape-small` | 63 by 55 | (30, 28) | small, walking, cross: all bare. `r` (16, 0, 44, 25), 28 by 25: behind 100 %, behind right 83 %, right 48 %, left 56 %, behind left 86 %. `b` (0, 21, 17, 38), 17 by 17: behind 47 %, front 71 %, front left 100 %, left 94 %, behind left 65 %. `g` (44, 21, 63, 43), 19 by 22: behind 63 %, behind right 78 %, right 100 %, front right 100 %, front 79 % |
| `shape-small-green` | 63 by 55 | (30, 28) | stage 2. `r` (16, 0, 44, 25), 28 by 25: behind 100 %, behind right 83 %, right 48 %, left 56 %, behind left 89 %. `g` (44, 21, 63, 43), 19 by 22: behind 63 %, behind right 78 %, right 100 %, front right 100 %, front 79 % |
| `shape-small-red` | 63 by 55 | (30, 28) | stage 3. `r` (16, 0, 44, 25), 28 by 25: behind 100 %, behind right 83 %, right 48 %, left 56 %, behind left 89 % |
| `shape-small-blows` | 63 by 55 | (30, 28) | small, bent over the light, blowing: all bare. `r` (16, 0, 44, 27), 28 by 27: behind 100 %, behind right 81 %, right 44 %, left 52 %, behind left 83 %. `b` (0, 21, 19, 38), 19 by 17: behind 42 %, front 58 %, front left 100 %, left 94 %, behind left 65 %. `g` (40, 21, 62, 43), 22 by 22: behind 50 %, behind right 77 %, right 100 %, front right 100 %, front 64 %, front left 23 % |
| `shape-small-blows-green` | 63 by 55 | (30, 28) | stage 2. `r` (16, 0, 44, 27), 28 by 27: behind 100 %, behind right 81 %, right 44 %, left 52 %, behind left 86 %. `g` (40, 21, 62, 43), 22 by 22: behind 50 %, behind right 77 %, right 100 %, front right 100 %, front 64 %, front left 23 % |
| `shape-small-blows-red` | 63 by 55 | (30, 28) | stage 3. `r` (16, 0, 44, 27), 28 by 27: behind 100 %, behind right 83 %, right 44 %, left 52 %, behind left 86 % |
| `shape-pine` | 36 by 46 | (18, 23) | the pine he throws; armor as it lies |
| `shape-leaf` | 8 by 10 | (4, 4) | a leaf of his laughter |

## Joints and centers

- Two bodies, or one with two drawings; *the point is the middle of his chest in both*, so he shrinks in place.
- **The pine in his raised hand**: its point at (-45, -44), turned by -62, at 0.8 of its size.
- **The lantern on the antler**: its middle at (40, -3) from his point, tall.
- **The light he blows at**: 45 in front of his point, small.

## To integrate it

- It has: prowls, lanes, strikes, rings, two drawings, a thing left on the ground.
- It lacks: size by where he is; going to a light and blowing it out; the lantern on him.
- **Sizes**: walking he is 98 by 86 with his antlers (92 by 88 said the text); the box is 108 by 92 for his raised arm. **Small, 63 by 51** (32 by 30 said the text): three parts of the least size need that; stage 3 leaves him 48 by 51 with his hands, his body alone is 40 by 32. He still shrinks by half.
- *Blowing, his front is at the lantern*: the player, who has just put it down, has to come round. The lantern at 45 leaves 20 cells and more to each part.
- `shape-*-lantern`: nothing is bare in them. **Take the lantern off before he throws**, as the text has it: `shape-throws-red` has none.
- The pine lies 36 by 46, not in a circle of 40; pull it out of sight after 4 s.
- In stage 1 and 2 of `throws` the arm and the lichen are on the left of the drawing; mirror for the other side.
