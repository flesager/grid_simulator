# The Carousel

![The Carousel](concept.png)

## Idea

Stand on the brake, and be let go.

## Inspiration

The steam roundabout. Checked: the first one on record was shown by Thomas Bradshaw at Bolton, on New Year's Day 1861; Savage of King's Lynn built his first in 1865. Horses that go up and down came later than that, so *ours do not*. Carved pigs of French and German fairs of the 19th century are to be found in the trade, cocks on roundabouts of many beasts; *the date of a dragon was not found*, and that the boiler stood in the middle in the 1860s was not confirmed either: say "in the time of steam" rather than a year. **Ours**: saddle cloths that fly up as it jolts; a brake one stands on. Beasts drawn from beasts, after no maker.

## Fight

As in `target/design/bosses9.md`. In short:

- **Weak points**: under the cloths, two **blue**, three **green**, one **red**, two with nothing; at the end the boiler's door, **red**.
- **The beast tells the color**: *a cock is blue, a horse is green, the pig is red, a dragon has nothing*. One can plan before the cloths are up.
- The cloth is thrown to the inner side: bare is what looks outside.
- Step up: pale, chevrons dark. Down: dark, chevrons pale.

## Letters and colors

- `b`, `g`, `r` what the cloths hide, the fire behind the door; `m` the mirrors of the boiler; `#` wood, brass, edges; `o` cloth, manes, iron, the floor.
- **Without color**, as in the last chapter: blue, thin lines; green, three bars; red, two wide bars. **Shut**, what is to come is told by small studs in a pale plate, out of reach: one for blue, three for green, two for red. Here the studs are the clasps of the cloths.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 60.

![All of it](shape.png) ![Horse](shape-horse.png) ![Its cloth up](shape-horse-up.png) ![It runs](shape-horse-loose.png) ![Cock](shape-cock-up.png) ![Pig](shape-pig-up.png) ![Dragon](shape-dragon.png) ![Its door open](shape-boiler-open.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 150 by 150 | (75, 75) | **to look at, not to load**: the whole, cloths down, the pig in front |
| `shape-horse` | 31 by 55 | (18, 24) | on its pole, cloth down |
| `shape-horse-up` | 31 by 55 | (18, 24) | cloth thrown up to the inner side. `g` (10, 13, 31, 37), 21 by 24: right 88 %, front 29, behind 19, inner side 0 |
| `shape-horse-loose` | 31 by 55 | (18, 24) | off its pole: legs out, cloth down |
| `shape-cock` | 42 by 53 | (21, 26) | on its pole, cloth down |
| `shape-cock-up` | 42 by 53 | (21, 26) | cloth thrown up to the inner side. `b` (13, 16, 33, 36), 20 by 20: right 95 %, front 25, behind 5, inner side 0 |
| `shape-cock-loose` | 42 by 53 | (21, 26) | off its pole: legs out, cloth down |
| `shape-pig` | 38 by 54 | (22, 23) | on its pole, cloth down |
| `shape-pig-up` | 38 by 54 | (22, 23) | cloth thrown up to the inner side. `r` (13, 10, 36, 36), 23 by 26: right 92 %, behind 52, front 17, inner side 0 |
| `shape-pig-loose` | 38 by 54 | (22, 23) | off its pole: legs out, cloth down |
| `shape-dragon` | 36 by 66 | (18, 34) | on its pole, cloth down |
| `shape-dragon-up` | 36 by 66 | (18, 34) | cloth up: planks, nothing |
| `shape-dragon-loose` | 36 by 66 | (18, 34) | off its pole: legs out, cloth down |
| `shape-disc` | 150 by 150 | (75, 75) | the floor that turns: drawn, no body |
| `shape-boiler` | 54 by 49 | (27, 22) | the boiler, 44 across, its door shut |
| `shape-boiler-open` | 54 by 49 | (27, 22) | `r` (12, 15, 42, 43), 30 by 28: front 93 %, all else 0 |
| `shape-valve` | 10 by 22 | (5, 5) | the whistle, blowing to the front |
| `shape-brake` | 20 by 20 | (10, 10) | a step, up |
| `shape-brake-down` | 20 by 20 | (10, 10) | pressed |
| `shape-board` | 62 by 8 | (31, 4) | stops waves |
| `shape-music-box` | 52 by 22 | (26, 10) | beside the disc; there each cloth lifts |

## Joints and centers

- Each beast is a body; its point is the foot of its pole, **58 cells from the middle** of the disc. One in eight: 45 degrees, 44 cells between two points. The pig leads; behind it come horse, cock, dragon, horse, cock, horse, dragon.
- **They turn clockwise on the screen**: at an angle `a` from the middle, turn the beast by `a` (right of the middle, its head is down). The other way round, `MIRRORED`.
- The whistle turns on the middle of the boiler, over all else. The boiler's door is to the front: turn the boiler to turn the door.
- Brakes 103 from the middle, their chevrons toward the disc; the boards 86 from it; the music box 89 behind.

## To integrate it

- It has: turns, rings, lanes, runs; the step of the rooms.
- It lacks: bodies carried by a disc, brakes.
- 150 across, as said. A beast is 42 to 48 long (34 said the text) and 24 to 32 wide, up to 36 with its cloth up: eight just fit. Orbit 58, not less.
- Text says beasts 20 wide: a part of 18 to 23 cells and its edge need more.
- **From outside, the neighbours do not cover a bare part; aslant along the rim they do.** The lamps of the rim are ivory, small, 72 from the middle: *no string lamps of the usual yellow in this fight*.
- When it comes back along the wall, bare, use `-up` as well.
- When a beast is down, its stub of a pole shows on the disc.
