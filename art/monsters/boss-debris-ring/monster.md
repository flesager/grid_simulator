# The Debris Ring

![The Debris Ring](concept.png)

## Idea

Break a wreck as one of its own color goes by: both fall in.

## Inspiration

The sky over us. **Confirmed**: Donald Kessler and *Burton Cour-Palais*, both of NASA, wrote in 1978 that pieces in orbit would break others, and make more pieces, until there is a belt of them (*Collision Frequency of Artificial Satellites*). On 10 February 2009 two satellites met over Siberia, one in service, one long dead: the first time that two whole ones did, by accident; nearly two thousand pieces large enough to be followed. *Two small things for `bosses12.md`*: there were two authors; and "makes ten" is only a way of speaking, it makes hundreds.

Sources: [the paper of 1978](https://ntrs.nasa.gov/citations/19780057167), [Kessler himself on it](https://aquarid.physics.uwo.ca/kessler/KesSym.html), [the European agency on 2009](https://www.esa.int/Space_Safety/Space_debris/About_space_debris).

**For the page of the bestiary**: *nothing to change*. A satellite built for about five years that still sends its temperatures is not even invented: one of 1974 was heard again after 21 years of silence, and still is ([its story](https://en.wikipedia.org/wiki/AMSAT-OSCAR_7)).

**Ours**: a crumpled box of foil, one wing left of two, a dish that is its whole face; it has *no eyes and no smile*. **Kept away from**: every robot of films with two round eyes; a real satellite, its name, its shape and its flag; stations and ships of films. No accident with people in it.

## Fight

As in `target/design/bosses12.md`. In short:

- **It turns with nobody** (`shape`), in the middle of the whirl. Two rings of wrecks round it, their points at 52 and at 88 from its own: `wreck-hull-*`, `wreck-mast-*`, in both rings, mixed.
- **A wreck broken alone** leaves `scrap`, `scrap-2`, `scrap-3` in its place, going round for 12 s.
- **Two of a color side by side**: `tie` between them, from the inner to the outer. Broken then, both fall on it: `hit`, *all that is left bare*. Dish on the left, wing on the right, battery in front.
- **After each act** it has `turned`: the next part alone, in front.
- `shake` round a wreck that is about to fly off.
- *What is gone*: a hole on its foil. **The end**: `empty`, and far out the `buoy`.

## Level

93, the drowned shore: two rings, and pairs in them.

## Letters and colors

- `b` its dish, `g` its wing of cells, `r` its battery, or a wreck of that color; `#` foil, masts, broken wood, scraps; `o` folds, holes.
- When they are not bare, dish, wing and battery are gray.
- **A wreck is told by its bars**, whatever its form: the form (hull or mast) says nothing, *it only keeps ten things from being alike*. The red ones are also the largest.
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a dark hole with three strokes in it, that stays in every pose. No dashes and no hollow outline: they mean other things.
- Body, floor and things beside it are white, black and gray in the room as well: *only `b`, `g`, `r` have a color*, from the start.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in the bosses since 41.

![At rest](shape.png) ![Its dish](shape-turned.png) ![Its wing](shape-turned-green.png) ![Its battery](shape-turned-red.png) ![Hit](shape-hit.png) ![Stage 2](shape-hit-green.png) ![Stage 3](shape-hit-red.png) ![Empty](shape-empty.png) ![A hull](shape-wreck-hull-blue.png) ![A hull](shape-wreck-hull-green.png) ![A hull](shape-wreck-hull-red.png) ![A mast](shape-wreck-mast-blue.png) ![A mast](shape-wreck-mast-green.png) ![A mast](shape-wreck-mast-red.png) ![A scrap](shape-scrap.png) ![The buoy](shape-buoy.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 72 by 53 | (33, 26) | it turns to nobody |
| `shape-green` | 72 by 53 | (33, 26) | stage 2, the blue part gone |
| `shape-red` | 72 by 53 | (33, 26) | stage 3, blue and green gone |
| `shape-turned` | 72 by 53 | (33, 26) | it looks at you: its dish. `b` (24, 34, 42, 50), 18 by 16: right 94 %, front right 100 %, front 100 %, front left 100 %, left 94 %, behind left 43 % |
| `shape-turned-green` | 72 by 53 | (33, 26) | its wing. `g` (32, 33, 58, 53), 26 by 20: behind 27 %, behind right 73 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 90 % |
| `shape-turned-red` | 72 by 53 | (33, 26) | its battery. `r` (18, 30, 48, 52), 30 by 22: behind right 52 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 47 % |
| `shape-hit` | 72 by 53 | (33, 26) | a pair has come down: all bare. `g` (45, 11, 72, 33), 27 by 22: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 89 %, behind left 35 %. `b` (0, 16, 18, 33), 18 by 17: behind 94 %, front 100 %, front left 100 %, left 100 %, behind left 100 %. `r` (18, 31, 48, 53), 30 by 22: right 91 %, front right 100 %, front 100 %, front left 100 %, left 91 % |
| `shape-hit-green` | 72 by 53 | (33, 26) | wing and battery. `g` (45, 11, 72, 33), 27 by 22: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 89 %, behind left 35 %. `r` (18, 31, 48, 53), 30 by 22: right 91 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 38 % |
| `shape-hit-red` | 72 by 53 | (33, 26) | the battery alone. `r` (18, 31, 48, 53), 30 by 22: behind right 53 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 38 % |
| `shape-empty` | 72 by 53 | (33, 26) | at the end |
| `shape-wreck-hull-blue` | 39 by 22 | (19, 11) | a wreck: the bow of a boat, three ribs behind, blue. `b` (10, 2, 28, 18), 18 by 16: behind 83 %, behind right 55 %, front right 55 %, front 94 %, front left 65 %, left 50 %, behind left 65 % |
| `shape-wreck-hull-green` | 39 by 22 | (19, 11) | a wreck: the bow of a boat, three ribs behind, green. `g` (9, 1, 29, 21), 20 by 20: behind 95 %, behind right 52 %, right 40 %, front right 52 %, front 100 %, front left 74 %, left 60 %, behind left 74 % |
| `shape-wreck-hull-red` | 39 by 22 | (19, 11) | a wreck: the bow of a boat, three ribs behind, red. `r` (5, 0, 33, 22), 28 by 22: behind 93 %, behind right 53 %, right 45 %, front right 59 %, front 100 %, front left 80 %, left 64 %, behind left 79 % |
| `shape-wreck-mast-blue` | 47 by 21 | (24, 11) | a wreck: a mast, its yard and top, a torn sail, blue. `b` (15, 2, 33, 18), 18 by 16: behind 100 %, behind right 68 %, right 50 %, front right 68 %, front 100 %, front left 64 %, behind left 64 % |
| `shape-wreck-mast-green` | 47 by 21 | (24, 11) | a wreck: a mast, its yard and top, a torn sail, green. `g` (14, 1, 34, 20), 20 by 19: behind 100 %, behind right 76 %, right 58 %, front right 68 %, front 100 %, front left 60 %, left 26 %, behind left 64 % |
| `shape-wreck-mast-red` | 47 by 21 | (24, 11) | a wreck: a mast, its yard and top, a torn sail, red. `r` (10, 0, 38, 21), 28 by 21: behind 100 %, behind right 75 %, right 62 %, front right 72 %, front 100 %, front left 69 %, left 33 %, behind left 72 % |
| `shape-scrap` | 14 by 11 | (7, 6) | a scrap; armor |
| `shape-scrap-2` | 13 by 12 | (7, 6) | another |
| `shape-scrap-3` | 17 by 8 | (9, 4) | another |
| `shape-shake` | 44 by 12 | (22, 6) | round a wreck that shakes; drawn only; in pieces, as it should be |
| `shape-tie` | 16 by 4 | (8, 2) | between a pair, 14 long; drawn only |
| `shape-foam` | 28 by 4 | (14, 2) | foam; drawn only |
| `shape-buoy` | 16 by 16 | (8, 8) | the buoy, at the end; drawn only |

## Joints and centers

- Its point is the middle of the box, and of the whirl; the same in all poses.
- **The wrecks lie along their ring**, bow first, the mast's yard first: turn them by their place on the ring, 90 degrees more.
- The three scraps 9 degrees apart, 3 cells in and out of the ring.
- `tie`: its point at 70 from the middle, along the line between the two.

## To integrate it

- It has: a flock and its places, breaks what is beside it, whirl, lanes.
- It lacks: two rings and their pairs; scraps that stay in a ring.
- **Changed: the red wrecks are 28 by 20 in color, not 24 across.** 24 is under the smallest red of the table. Blue 18 by 16, green 20 by 18. Stem, ribs, yard and top stand out before and behind, up to 45 long in all, *along the ring*: across it nobody is more than 21, so the 36 between the rings stay free for 15, and a ship of 6 goes through.
- **If the ends are in the way**, give them no body, and only the colored part one.
- **It is 58 by 39, and `hit` 72 by 53** (46 by 46 said the text), for the parts beside it: 39 to the right of its point. The inner ring begins at 41: *it fits, and barely*. While it is hit, the pair has gone from the ring.
- It is drawn for a front; it may be turned, as a whole, to look.
- Shapes of wrecks can be chosen at random; colors never.
