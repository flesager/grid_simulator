# The Ball Lightning

![The Ball Lightning](concept.png)

## Idea

Lay it a road that ends in the earth.

## Inspiration

Nature, and it is still not explained. Checked: some **25 cm across** on average, now and then much more, bright, a few seconds, a smell of sulphur after it. Told of for long: a ball at Widecombe in Devon, 21 October 1638, "as large as a mill-stone", in a church; and what is likely the oldest one in England is in the chronicle of the monk Gervase of Canterbury, at the end of the 12th century (found by historians in Durham). That it comes in by the chimney and visits the kitchen is told everywhere; *no first source of it was found*: say "they say". **Ours**: a core one can hit, in a crown of sparks; three of them.

## Fight

As in `target/design/bosses8.md`. In short:

- **Weak points**: the core of each ball: **blue**, **green** or **red**.
- Four states to tell apart at a glance, without color: a closed crown (*nothing to do*); a wide crown with long sparks (*away from it*); no crown, four ends of spark (*now*); flat, torn, spent drops round it (*now, and it cannot move*).

## Letters and colors

- `b`, `g`, `r` the core; `#` sparks, drops. Between crown and core it is **empty** (`.`). No `o` but the marks.
- **Without color**, as in all this chapter: blue, thin lines; green, three bars; red, two wide bars. The cores differ in outline too: blue round and small, green in three lobes, red large and broad.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side.

![Crown shut](shape.png) ![Green](shape-green.png) ![Red](shape-red.png) ![Swollen](shape-swollen.png) ![Bare](shape-bare.png) ![Bare](shape-green-bare.png) ![Flat](shape-flat.png) ![Flat](shape-red-flat.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 48 by 46 | (24, 23) | blue in its crown. `b` (17, 16, 31, 30): shut on all sides |
| `shape-green` | 48 by 46 | (24, 23) | green in its crown |
| `shape-red` | 48 by 46 | (24, 23) | red in its crown |
| `shape-swollen` | 48 by 46 | (24, 23) | blue, about to strike |
| `shape-green-swollen` | 48 by 46 | (24, 23) |  |
| `shape-red-swollen` | 48 by 46 | (24, 23) |  |
| `shape-bare` | 48 by 46 | (24, 23) | blue, crown off. `b` (16, 15, 32, 31), 16 by 16: 44 to 62 % open on every side |
| `shape-green-bare` | 48 by 46 | (24, 23) | `g` (13, 12, 35, 32), 22 by 20: 59 to 65 % |
| `shape-red-bare` | 48 by 46 | (24, 23) | `r` (12, 11, 35, 35), 23 by 24: 54 to 74 % |
| `shape-flat` | 48 by 46 | (24, 23) | blue, drained. `b` (14, 15, 35, 30), 21 by 15: 73 to 100 % |
| `shape-green-flat` | 48 by 46 | (24, 23) | `g` (11, 13, 37, 33), 26 by 20: 80 to 100 % |
| `shape-red-flat` | 48 by 46 | (24, 23) | `r` (8, 12, 40, 34), 32 by 22: 77 to 100 % |

## Joints and centers

- Three bodies; each turns and sways round its point, the middle of the core. Turning it slowly as it floats makes the crown alive; the marks turn with it.
- On an earth, flat: its point on the middle of the stake.
- The crown is 28 across, 34 swollen, 48 with its sparks. The arc between two balls goes from point to point.

## To integrate it

- It has: stalk, flutter, strikes, several bodies.
- It lacks: following wet ground to its end; the thin line between two balls.
- The crown must stop waves *even where the drawing leaves a hole of one cell*: shelter it by the rules, as shut parts are.
- 48 by 46 only for the swollen sparks; a ball that floats is 32 across.
