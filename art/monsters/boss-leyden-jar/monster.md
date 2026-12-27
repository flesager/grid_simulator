# The Leyden Jar

![The Leyden Jar](concept.png)

## Idea

Join its chain to its own foot.

## Inspiration

The object. Checked, and to correct in `bosses8.md`: **Ewald von Kleist**, a cleric of Pomerania, had it first, on 11 October 1745, with a nail in a medicine bottle; at Leiden, Musschenbroek and his circle a little later; his letter to Reaumur is of **20 January 1746**. In it, "a new but terrible experiment", his whole body "shaken as by a lightning stroke", and he would not take it again *for all the kingdom of France*: true. The first jar had water and a nail, **no tin and no chain**: metal foil outside came from London in 1746, the brass rod with a chain in it is of the next years. Ours is the later jar, with its chain outside, dragging, *for the fight*: that part is ours, as are the feet of glass. It lies on its side and walks base last: so seen from above it is a bottle.

## Fight

As in `target/design/bosses8.md`. In short:

- **Weak points**: behind the glass **blue** and **green**, one on each side of the rod; under the tin **red**.
- How full it is: white bands on the tin, one, two, three, four, filling from its base to the glass. Four: it bursts out all round.
- Emptied: bands gone, glass open (`shape-open`); in the last stage the tin too (`shape-open-red`).
- After a ring its stopper is open: use `shape-open` as well, that is what bare looks like.

## Letters and colors

- `b`, `g`, `r`; `#` brass, edges, bands of light; `o` tin, feet. In the glass it is **empty** (`.`), and what floats there is held by nothing: meant.
- **Without color**, as in all this chapter: blue, thin lines; green, three bars; red, two wide bars. The bands of light are white and as wide as the tin: they are not marks of a color.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 50.

![A quarter](shape.png) ![Half](shape-half.png) ![Three quarters](shape-three-quarters.png) ![Full](shape-full.png) ![Glass open](shape-open.png) ![Tin open](shape-open-red.png) ![Link](shape-link.png) ![Its end](shape-chain-end.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 82 by 99 | (41, 53) | a quarter full, shut |
| `shape-half` | 82 by 99 | (41, 53) | two bands |
| `shape-three-quarters` | 82 by 99 | (41, 53) | three |
| `shape-full` | 82 by 99 | (41, 53) | four |
| `shape-open` | 82 by 99 | (41, 53) | dark, glass open. `b` (17, 52, 36, 68), 19 by 16: from its side (left) 100 %, front 26 %; `g` (44, 48, 67, 69), 23 by 21: right 81 %, front 30 % |
| `shape-open-red` | 82 by 99 | (41, 53) | dark, tin open. `r` 30 by 24, from (26, 15): from behind 73 %, a little aslant from the sides. Blue and green are not in it |
| `shape-link` | 10 by 16 | (5, 8) | a link of the chain, hollow |
| `shape-chain-end` | 14 by 18 | (7, 9) | the plate at its end: *what has to stand in the water* |

## Joints and centers

- One body that walks and turns round its point, the middle of the jar: 8 cells in front of the tin's edge. Knob: 40 cells in front of the point; sparks leave from there.
- **The chain** hangs from the ring, 50 cells behind the point: six links, 9 cells apart, then the end, each looking at the one before; 54 to 58 long. Each piece turns round its own point.
- **Its foot**: the two feet beside the tin, 35 cells to the left and right of the point, 17 behind it.

## To integrate it

- It has: stalk, tails (what a head drags), lanes, ring.
- It lacks: a level, and the ring closed by water.
- `r` is in no file but `shape-open-red`, and `b`, `g` not in that one: as for the Hourglass, whose recipe adds what is missing.
- In stage 3 use the same four files with blue and green broken.
- 82 by 99 with feet, knob and ring, in place of 72 across; the jar itself is 61 by 66.
