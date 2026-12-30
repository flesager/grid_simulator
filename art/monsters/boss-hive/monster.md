# The Hive

![The Hive](concept.png)

## Idea

The door is narrow, but it is open.

## Inspiration

The animal, and Karl von Frisch, Nobel Prize 1973, with Lorenz and Tinbergen. Checked: a straight run, wagging, for what is far, its angle the way, its length the distance; a round for what is within 50 to 100 meters, that says *near* and not *where*. **To correct in `bosses11.md`, the page**: in the 1920s he read the two dances wrong, as nectar and pollen; he put it right around 1944 to 1946. So *"it took a man twenty years to read it right"*, not thirty. And bees seem to have *one* dance, so short for what is near that it looks like a round. A skep is right: coils of straw, one way in, at the foot; a full one holds some tens of thousands, so "six thousand sisters in her way" is modest, not wrong. **Ours**: a skep with three holes the bees have bitten in it, eyes in each. No queen with a crown, no bee with a smile.

## Fight

As in `target/design/bosses11.md`. In short:

- **The hole** is empty cells, 12 wide and 36 deep, always open; at its end the part, 12 by 12. *Stage by stage it is another one, in the same place.*
- **She dances** on the board: `bee-runs` and `bee-runs-2` in turn, 6 ticks each, *her head the way they will go*: turned by quarters, and `-aslant` for the four ways between. `bee-rounds` for the near dance, turned as she goes.
- `hums`: those inside look round; show it with the guards.
- **They push a comb out** (`comb`): the same part, 24 to 30 wide, on the board, in front. *The hole is stopped behind it.*
- *Wax gone*: a sewn place on the straw, left. *Brood gone*: a second one, right. **The end**: `quiet`, the hole empty, all asleep.

## Level

87, the apiary, large: the right step in the right coat.

## Letters and colors

- `b` wax, `r` brood, `g` the cell of the queen; `#` edges, stitches of the straw, wings; `o` straw, bees, peepholes; `.` in the middle of the skep: *the hole, really open*.
- No yellow bees: dark, their bands pale. No honey.
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a sewn place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![The wax](shape.png) ![The brood](shape-red.png) ![The cell](shape-green.png) ![They look round](shape-hums.png) ![The wax, out](shape-comb.png) ![The brood, out](shape-comb-red.png) ![The cell, out](shape-comb-green.png) ![Quiet](shape-quiet.png) ![She runs](shape-bee-runs.png) ![Aslant](shape-bee-runs-aslant.png) ![A round](shape-bee-rounds.png) ![A guard](shape-guard.png) ![The swarm](shape-swarm.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 98 by 109 | (49, 46) | the skep; at the end of the hole, blue; the wax. `b` (43, 38, 55, 50), 12 by 12: front 100 % |
| `shape-red` | 98 by 109 | (49, 46) | stage 2, the brood. `r` (43, 38, 55, 50), 12 by 12: front 100 % |
| `shape-green` | 98 by 109 | (49, 46) | stage 3, the cell of the queen. `g` (43, 38, 55, 50), 12 by 12: front 100 % |
| `shape-hums` | 98 by 109 | (49, 46) | those inside look round; the wax. `b` (43, 38, 55, 50), 12 by 12: front 100 % |
| `shape-hums-red` | 98 by 109 | (49, 46) | stage 2, the brood. `r` (43, 38, 55, 50), 12 by 12: front 100 % |
| `shape-hums-green` | 98 by 109 | (49, 46) | stage 3, the cell of the queen. `g` (43, 38, 55, 50), 12 by 12: front 100 % |
| `shape-comb` | 98 by 109 | (49, 46) | a comb on the board; the wax. `b` (35, 87, 63, 106), 28 by 19: right 95 %, front right 100 %, front 100 %, front left 100 %, left 95 % |
| `shape-comb-red` | 98 by 109 | (49, 46) | stage 2, the brood. `r` (34, 82, 64, 108), 30 by 26: right 77 %, front right 100 %, front 100 %, front left 100 %, left 77 % |
| `shape-comb-green` | 98 by 109 | (49, 46) | stage 3, the cell of the queen. `g` (37, 82, 61, 109), 24 by 27: right 70 %, front right 96 %, front 100 %, front left 100 %, left 70 % |
| `shape-quiet` | 98 by 109 | (49, 46) | at the end: the hole empty |
| `shape-board` | 42 by 16 | (21, 8) | the board, 40 by 14 and its edge; *drawn only*, waves pass over it |
| `shape-bee-runs` | 32 by 34 | (16, 15) | she runs, her tail to one side; drawn only |
| `shape-bee-runs-2` | 32 by 34 | (16, 15) | to the other |
| `shape-bee-runs-aslant` | 32 by 34 | (16, 15) | the same, 45 degrees |
| `shape-bee-runs-aslant-2` | 32 by 34 | (16, 15) | to the other side |
| `shape-bee-rounds` | 32 by 34 | (16, 15) | she runs in a round |
| `shape-guard` | 16 by 15 | (8, 7) | a guard |
| `shape-swarm` | 50 by 45 | (24, 21) | the swarm, for a lane of 46, step 1; several pieces, as it should be |
| `shape-swarm-2` | 50 by 45 | (24, 21) | step 2 |

## Joints and centers

- Its point is the middle of the skep, 46 from its back: *that much from the wall*.
- **The way in**: its mouth from (-6, 40) to (6, 40); the part from (-6, -8) to (6, 4), so 36 of hole before it. Two lips of straw stand 6 cells out beside the mouth: 42 in all if one counts them.
- The board's point (0, 49); hers (0, 49) too, drawn over it; the comb's middle (0, 51).
- Trees: 40 cells before the mouth, 30 degrees off: their middles near (-32, 95) and (32, 95). 16 cells of lane between them.

## To integrate it

- It has: planted, lanes there and back, ring strike, shots that home, grates.
- It lacks: a hole that is no opening in time; the dancer.
- **Sizes**: 98 by 92 (96 by 80 said the text), its handle and lips in it; 106 deep with a comb out.
- **Body by cells, not by a box**: the hole must stay open for waves, and shut for the ship (6 wide: it fits! *close the mouth to the ship with a rule*, or she flies in).
- The part in the hole is under every least size on purpose: only what comes down the hole meets it, and there it is the whole width.
- `comb`: no body behind it in the hole for those 1.8 s; harm there counts for the same part.
- *The bee stands before the mouth*: draw her at full strength, but no body, and move her 14 to the side when a shot is in the hole if it hides the light at its end.
