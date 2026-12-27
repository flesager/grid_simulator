# The Gates of Ys

![The Gates of Ys](concept.png)

## Idea

Strike a gate while its own water touches it.

## Inspiration

Brittany: Ker-Is, the city below the sea, its dike, its sluices, the key taken one night. Checked, and to correct in `bosses8.md`: the oldest texts (Pierre Le Baud, 1480) have the king and the drowned city, **neither key nor daughter**; those come with Albert Le Grand, in the 17th century. The key is of gold or of silver according to the teller. **The number of gates changes**: most have *one* gate and sluices, others "the gates of the sea"; *three* is ours, for the three colors. **Bronze is attested**: "the key of the sluices, to open the gate of brass" (*la porte d'airain*, in the tale as told by Du Laurens de La Barre, 19th century). As in the design, no king, no daughter, no saint: only a wall. **Ours**: the clasps, the plates; a row of waves on the bronze in place of any sign.

## Fight

As in `target/design/bosses8.md`. In short:

- **Weak points**: the clasp in the middle of the bar of each gate: left **green**, middle **blue**, right **red**.
- Shut: a cover over the clasp, a slit of color. Bulging: the leaves bow out, the bar bends, one crease beside each hinge: *it will open*. Ajar: the leaves lean out, a gap of 20, *the clasp bare, hanging in the gap*. Welded: a white scar, no color left.

## Letters and colors

- `g`, `b`, `r` the clasps; `#` bronze, edges, weld; `o` granite, plates, rivets, slits. The gap of an open gate is **empty** (`.`).
- **Without color**, as in all this chapter: blue, thin lines; green, three bars; red, two wide bars. Their outlines differ: green a knot in three, blue small and round, red a broad plate.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 50.

![All of it](shape.png) ![The wall](shape-wall.png) ![Shut](shape-green.png) ![It bulges](shape-green-bulges.png) ![Ajar](shape-green-ajar.png) ![Ajar](shape-blue-ajar.png) ![Ajar](shape-red-ajar.png) ![Welded](shape-welded.png) ![A plank](shape-plank.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 264 by 50 | (132, 23) | all of it, shut: what one sees first, and for its medal |
| `shape-wall` | 264 by 50 | (132, 23) | the four piers and the sill: for the fight, with a gate laid in each bay |
| `shape-green` | 64 by 41 | (32, 17) | shut |
| `shape-green-bulges` | 64 by 41 | (32, 17) | about to open |
| `shape-green-ajar` | 64 by 41 | (32, 17) | `g` (18, 19, 46, 39), 28 by 20: front 64 % |
| `shape-blue` | 64 by 41 | (32, 17) | shut |
| `shape-blue-bulges` | 64 by 41 | (32, 17) |  |
| `shape-blue-ajar` | 64 by 41 | (32, 17) | `b` (21, 20, 43, 37), 22 by 17: front 82 % |
| `shape-red` | 64 by 41 | (32, 17) | shut |
| `shape-red-bulges` | 64 by 41 | (32, 17) |  |
| `shape-red-ajar` | 64 by 41 | (32, 17) | `r` (15, 17, 49, 41), 34 by 24: front 88 % |
| `shape-welded` | 64 by 41 | (32, 17) | welded, the same for the three |
| `shape-plank` | 24 by 8 | (12, 4) | a plank of a wreck, 24 long; it turns as it floats |

## Joints and centers

- Planted, the sea behind it. Point of the wall: (132, 23), its middle.
- **Bays**: 80 to the left, 0, 80 to the right of it. A gate is laid with its point there, on the same line. Every file of a gate has one size and one point.
- The tongue of water starts 20 cells in front of the point of a gate, 20 wide, and widens to 60. The next bay begins 50 cells aside: a tongue wets one bay only.

## To integrate it

- It has: wall-bound, winds (the shove), strikes, rain on a block.
- It lacks: water that comes and goes by itself.
- 264 by 50, larger than any body so far: `render.py` says so, meant. `shape-wall` is one piece, thanks to the sill behind the gates.
- Fixed bodies side by side: gates can be parts of one body, whose drawing changes bay by bay (`Canvas::lay`).
