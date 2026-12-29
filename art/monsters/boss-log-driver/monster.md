# The Log Driver

![The Log Driver](concept.png)

## Idea

Be quiet while he is on the river.

## Inspiration

The *draveurs* of Quebec. Checked: the drive with the thaw, from the 19th century (earlier here and there) to about 1970; poles with a spike and a hook; **boots with nails under them**, for the logs; long days in the water to the waist. In 2021 the National Assembly of Quebec honored them. The arrow sash (*ceinture flechee*) is that of the French Canadians and the Metis of the 19th century, voyageurs first of all: *I found no source that says log drivers wore it at work*. It is likely for a holiday; keep it, and do not call it their uniform. **Also not found, and to say as a tale**: that they could not swim, and the cat. **Ours**: a felt hat, a moustache, an open face, a woollen shirt, striped wool under it all; boots waxed so well that they throw a wave back. *No song and no film was looked at or used*; no knitted cap, no checked shirt, no axe: no picture-book woodcutter either. Nobody is laughed at: he is good at it, until there is no log.

## Fight

As in `target/design/bosses10.md`. In short:

- **On the logs** (`shape`): his pole across, coat shut by his sash, boots dry, `m`: they throw waves back. Nothing to hit.
- **Quiet**: `shape-looks`, he looks at his feet; then `shape-water`: hands up, *in to the sash, his boots floating beside him, wet and red*. All that is left is bare.
- **After each log he rolls** (`shape-rolls`, the log a file of its own) he wipes his brow, hat in hand (`shape-wipes`): the next part alone, *in front*. In stage 3 he stands with his feet together, *boots wet*.
- *Sash gone*: the coat hangs open. *Shirt gone*: striped wool. They stay so in every pose.

## Level

79, the river: *what bears whom*, and to stop firing at who comes at you.

## Letters and colors

- `b` sash, `g` shirt, `r` both boots, wet; **`m` his boots, dry**; `#` edges, skin, pole; `o` cloth, hat, wood.
- **Without color**, as in the last chapters: blue, thin lines; green, three bars; red, two wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![On the logs](shape.png) ![Stage 2](shape-green.png) ![Stage 3](shape-red.png) ![His pole](shape-pole.png) ![One foot on the log](shape-rolls.png) ![He jumps](shape-stamps.png) ![No log](shape-looks.png) ![His sash](shape-wipes.png) ![His shirt](shape-wipes-green.png) ![His boots](shape-wipes-red.png) ![In the water](shape-water.png) ![Stage 3, in the water](shape-water-red.png) ![The log](shape-log.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 81 by 76 | (40, 36) | he dances on the logs, his pole across; stage 1 |
| `shape-green` | 81 by 76 | (40, 36) | stage 2, no sash |
| `shape-red` | 81 by 76 | (40, 36) | stage 3, in striped wool |
| `shape-pole` | 81 by 76 | (40, 36) | his pole over his shoulder |
| `shape-pole-green` | 81 by 76 | (40, 36) | stage 2 |
| `shape-pole-red` | 81 by 76 | (40, 36) | stage 3 |
| `shape-rolls` | 81 by 76 | (40, 36) | one foot forward, on the log |
| `shape-rolls-green` | 81 by 76 | (40, 36) | stage 2 |
| `shape-rolls-red` | 81 by 76 | (40, 36) | stage 3 |
| `shape-stamps` | 81 by 76 | (40, 36) | he jumps, his pole over his head |
| `shape-stamps-green` | 81 by 76 | (40, 36) | stage 2 |
| `shape-stamps-red` | 81 by 76 | (40, 36) | stage 3 |
| `shape-looks` | 81 by 76 | (40, 36) | he looks at his feet |
| `shape-looks-green` | 81 by 76 | (40, 36) | stage 2 |
| `shape-looks-red` | 81 by 76 | (40, 36) | stage 3 |
| `shape-wipes` | 81 by 76 | (40, 36) | he wipes his brow: his sash. `b` (30, 40, 51, 56), 21 by 16: front right 26 %, front 81 % |
| `shape-wipes-green` | 81 by 76 | (40, 36) | his shirt. `g` (29, 33, 51, 53), 22 by 20: front 95 %, front left 20 % |
| `shape-wipes-red` | 81 by 76 | (40, 36) | his boots, wet. `r` (26, 51, 54, 73), 28 by 22: behind right 48 %, right 95 %, front right 100 %, front 100 %, front left 100 %, left 91 % |
| `shape-water` | 81 by 76 | (40, 36) | in the water, all bare; in two pieces. `g` (30, 30, 50, 48), 20 by 18: front left 36 %, left 56 %. `r` (53, 36, 81, 61), 28 by 25: behind 57 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 78 %. `b` (30, 48, 50, 62), 20 by 14: front right 95 %, front 100 %, front left 100 %, left 100 %, behind left 43 % |
| `shape-water-green` | 81 by 76 | (40, 36) | stage 2. `g` (30, 30, 50, 48), 20 by 18: front right 40 %, front 100 %, front left 84 %, left 56 %. `r` (53, 36, 81, 61), 28 by 25: behind 57 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 97 %, left 52 % |
| `shape-water-red` | 81 by 76 | (40, 36) | stage 3, only the boots. `r` (53, 36, 81, 61), 28 by 25: behind 57 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 56 % |
| `shape-log` | 48 by 20 | (24, 10) | the log he rolls, across, 48 wide; armor |
| `shape-pebble` | 8 by 6 | (4, 3) | a pebble |

## Joints and centers

- One body; its point is the middle of his chest.
- **The log he rolls**: its point 40 in front of his, under his forward boot: draw it first.
- On a log of the room: his boots are 16 to 34 in front of his point: put the point 20 behind the middle of the log.
- His pole reaches 52 from his point (`pole`).
- In the water the middle of the boots is 27 to the right and 12 in front.

## To integrate it

- It has: goes from place to place, lanes, arc, ring.
- It lacks: a road of forgotten logs he may stand on; in the water.
- He is 63 by 67 with his pole, some 46 wide without (40 by 42 said the text): boots, sash and shirt lie one before the other, and each has its least size.
- **In the water the shirt is behind the sash**: from the front the sash first, from his free side both. The boots float on the other side: aim at them from there or from in front.
- Red is last by its strength, not by its place: in stages 1 and 2 the boots are bare in the water as well.
- Rings on the water, and the log that is gone, in dashes, are yours to draw; *no fireflies of the logs within 20 cells of him* as he is in there.
- `m` is a mirror for the waves: they come back at the player from his boots.
- Mirror the file to have the boots upstream or down.
