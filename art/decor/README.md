# The decor

Proposals. Chosen by the user, and in the game (`crates/game/src/decor`): the three walls, mirror A with the marks of B,
doors C and the gong, the dust, the room before a boss; chosen and still to come: the marks on the ground. The sheets are drawn in cells (4 pixels each); the
`in-place-*.png` lay each proposal over a real picture of the game, waves included, one screen of 480 by 300 cells.

| Sheet | In place |
|---|---|
| [1. The walls](1-walls.png) | [the old country](in-place-walls-tale.png), [the works](in-place-walls-works.png), [the drowned shore](in-place-walls-sea.png) |
| [2. The mirrors](2-mirrors.png) | [A, silvered glass](in-place-mirrors-1.png), [B, the bounce](in-place-mirrors-2.png), [C, the blade](in-place-mirrors-3.png) |
| [3. The doorways](3-doorways.png) | [A, the leaves](in-place-doors-1.png), [B, the wheel](in-place-doors-2.png), [C, the strings](in-place-doors-3.png) |
| [4. The room before a boss](4-before-a-boss.png) | [in the works](in-place-buffer.png) |
| [5. Small things](5-small-things.png) | [marks and dust](in-place-small-things.png) |

**What stands behind the walls**, in the game too: the houses of the village (`house-N`, dark, with a window lit, all lit), its
street lamps and fences, the hearths and the anvil of the forge. Each `.png` is drawn from its `.svg` by `make.py`, 5 pixels a
cell, and laid in the rock by `crates/game/src/decor/fittings.rs`. They keep the rules below: nothing is lighter than the edge of
the rock but windows, lamps and fires, all warm.

All of it is our own; the medals are cut from the bosses' own shapes.

## Rules kept

- **Hues are words here.** Blue, green, red and violet only show on what waits for that color: the lights of a door,
  the rim of a door that any cannon opens. The bomb keeps its own four. White stays the armor's, yellow a warning, pale blue the mirrors'.
- **The rock steps back.** Only its edge is light. On the three pictures the screen is a third darker than today
  (mean grey 53 before, 35 after), and the waves that much brighter to the eye.
- **The edge stands out more than today's rock**: the least difference from any wave, by the measure of `colors.rs`
  (ΔE), is 24, 29 and 21 for the three themes, against 17 now.
- **Color-blind palette**: the edge must take the light grey the rock has there today (ΔE 16). The dull one would be lost
  among grey waves (ΔE under 2). The rest of the drawing does not change. Doors and triggers also carry a small wave,
  short, middle or long: they are read without their color.
- **Nothing lies.** Walls stay where they are. On the ground: only open lines and dots, 15 % of a pale grey.
  Two exceptions, to know of: the gong is 17 cells wide in a door 12 thick, and the glass's frame is 6 thick on a plate of 3.

## How to draw it

| | When | With what |
|---|---|---|
| Walls | once, as a level loads, into a texture | 160 (the shore) to 2,000 (the works) shapes a screen; how deep a cell is in the rock gives the tones |
| Marks on the ground, floor, passages, medal | once, into the same texture or one of its own | lines, discs; the medal is one rectangle a run of cells |
| Mirrors, doors, nest, bomb stand | each frame, when in view | A long mirror: 25 shapes (A), 30 (B), 8 (C). A door: 20 to 30 |
| Dust | each frame | 70 short lines, each reading the wave at its place |

- The texture goes **over** the waves, with holes where the ground is open. Marks on the ground go over them too, at 7 to 20 % opacity.
- **What costs the most is the walls**: not in time, since they are drawn once, but in memory and in work. A map of 1560 by 1500
  cells at 2 pixels a cell takes 36 MB. In squares made when they come near, it is less: the game
  keeps up to 80 of 100 cells, about 50 MB at 4 pixels a cell (worked out, not measured).
- Drawn each frame instead, they would be the dearest thing on the screen. Do not.

These figures are counted or worked out, not timed in the game.

The scripts that made the pictures are in `target/design/draw/` (`d_sheets.py`, `d_place.py`), outside the repository.
