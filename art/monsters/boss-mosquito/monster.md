# The Mosquito

![The Mosquito](concept.png)

## Idea

Keep still, and it comes.

## Inspiration

Summer. Checked: only the females bite, they need blood for their eggs; the males live on the juice of plants (CDC). The drop of rain: Dickerson, Shankles, Madhavan and Hu, of the Georgia Institute of Technology in *Atlanta*, in *PNAS*, *2012*: **drops weigh 2 to 50 times as much as a mosquito**, and it lives through the blow *because it is so light*: the drop hardly slows down. **To correct in `bosses12.md`**: not "fifty times as much" but **"up to fifty times as much"**. That its hum is the beat of its wings is right (a female of *Aedes aegypti* about 400 beats a second, a male 600: Cornell). That it is silent once it sits follows from that; I found it written nowhere.

**Ours**: a round one with a sign on its body, a ring under it, a whine that is drawn. **Kept away from**: talking insects of films and cartoons, clothes, hats, a syringe for a beak, blood. *Its beak is a straight thread, and no drop hangs from it.* She is large and slow, and that is all that is said of her: no lipstick, no lashes, no crown.

## Fight

As in `target/design/bosses12.md`. In short:

- **Two layers.** What can be hit is `body`, and nothing else is a body. Legs, wings and head are drawn: under it (`sits`, `back`, `flies`) or over it (`kicks`). The same point for all of one.
- **In flight** (`flies`, `flies-2`, 6 ticks each): draw it and its `ring`; no body. *Nothing hits it.*
- **It sits**: `sits` and `body`, from the tick its feet are down.
- **One hit**: `back`, `body`, and over it `kicks`, `kicks-2`, 14 ticks each: its eyes look at one another. Then it turns over and flies.
- **It has bitten**: `full-body`, 30 by 26, with `full-sits`, or `full-flies` and `-2`, slow, 12 ticks each: *it can be hit in the air too*.
- **Stage 2**: `leaf-shadow`, `-2`: no ring under it, no strokes round it. *That is how one tells it, without a sound.*
- **Stage 3**: `she-*`; `gnat`, `gnat-2`, three of them, bodies, any wave.
- **It teases**: its `ring` turns dark, (70, 72, 84), 2.4 wide in place of 1.2.

## Level

96, short: relief after the harbor. After `still_yard`: here nothing helps but to be still.

## Letters and colors

- `b` it, `r` she; `#` threads, wings, eyes; `o` dark, the lines of the sign.
- **It has no gray body: what it is, is what one can hit.** The smallest boss, and the only one without a place that reflects.
- **Without color**: blue, five thin lines; green, three bars; red, two wide bars; **violet, a single one, the widest**: one more wave gone each time, as in the sign (3, 2, 1, a half). What is gone, a sewn or mended place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 90.

![She](shape.png) ![It](shape-body.png) ![It sits](shape-sits.png) ![On its back](shape-back.png) ![Its legs](shape-kicks.png) ![In flight](shape-flies.png) ![Full](shape-full-body.png) ![Full, sitting](shape-full-sits.png) ![On her back](shape-she-back.png) ![A small one](shape-gnat.png) ![Not one](shape-leaf-shadow.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 56 by 51 | (28, 26) | she, whole, sitting: for the book and the door. `r` (13, 12, 43, 35), 30 by 23: behind 53 %, behind right 48 %, right 30 %, left 30 %, behind left 48 % |
| `shape-body` | 40 by 36 | (20, 16) | it, thin. `b` (12, 8, 28, 23), 16 by 15: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-sits` | 40 by 36 | (20, 16) | it sits: legs, wings, head; under the body |
| `shape-back` | 40 by 36 | (20, 16) | on its back: wings, head; under |
| `shape-kicks` | 40 by 36 | (20, 16) | six legs; over |
| `shape-kicks-2` | 40 by 36 | (20, 16) | step 2 |
| `shape-flies` | 40 by 36 | (20, 16) | in flight, beat 1; under |
| `shape-flies-2` | 40 by 36 | (20, 16) | beat 2 |
| `shape-full-body` | 54 by 49 | (27, 24) | it, full. `b` (11, 10, 43, 38), 32 by 28: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-full-sits` | 54 by 49 | (27, 24) | it sits, full; under |
| `shape-full-flies` | 54 by 49 | (27, 24) | in flight, full, beat 1; under |
| `shape-full-flies-2` | 54 by 49 | (27, 24) | beat 2 |
| `shape-she-body` | 60 by 51 | (30, 26) | she. `r` (15, 12, 45, 34), 30 by 22: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-she-sits` | 60 by 51 | (30, 26) | she sits; under |
| `shape-she-back` | 60 by 51 | (30, 26) | on her back; under |
| `shape-she-kicks` | 60 by 51 | (30, 26) | six legs; over |
| `shape-she-kicks-2` | 60 by 51 | (30, 26) | step 2 |
| `shape-she-flies` | 60 by 51 | (30, 26) | in flight, beat 1; under |
| `shape-she-flies-2` | 60 by 51 | (30, 26) | beat 2 |
| `shape-gnat` | 16 by 12 | (8, 6) | one of the three that land with her, a body |
| `shape-gnat-2` | 16 by 12 | (8, 6) | wings open |
| `shape-ring` | 30 by 30 | (15, 15) | the ring on the ground, 30 across; drawn only |
| `shape-leaf-shadow` | 12 by 19 | (6, 8) | the one without a whine; drawn only |
| `shape-leaf-shadow-2` | 13 by 17 | (6, 7) | step 2 |
| `shape-lamp` | 20 by 24 | (10, 14) | the lamp on the wall; drawn only |

## Joints and centers

- The point is the middle of its body, behind its head; the point of `ring` its middle. *In the air draw it 8 cells above its ring*, and let that go to nothing as it lands.
- The end of its beak: 20 in front of the point thin, 25 full, 25 for her. **It lands with its front to Echo, 29 cells from middle to middle**: the beak ends 4 cells before the nearest mouth, 18 lie between the bodies.
- It sits by the lamp with its front to the wall, 14 cells from it.

## To integrate it

- It has: stalks, dashes, sits; `quiet_for`.
- It lacks: comes to who is still and quiet; thin and full; a body with drawn layers under and over.
- **Its whine, in strokes**: 3 strokes in a ring, each 22 degrees long, 0.6 wide, (201, 204, 216); 4 rings, the first 17.4 from its middle, 2.1 apart when it is near (under 40 cells from one), 5 when far; each ring 23 degrees further round and weaker: 0.85, 0.64, 0.42, 0.21. They go outward, a ring every 5 ticks near, 12 far. *When it sits they stop.*
- **Echo bitten**: on the fin that is nearest, a small swelling: a disc of 0.9 cell, (228, 228, 234), its edge dark, for 5 s. On white it is seen by its edge.
- **Rain that stands in the air**: drops 1.5 wide, 2.8 long, (174, 177, 191), 0.8 strong, one for each 130 square cells of floor; at the end they fall.
- Sizes: thin 16 by 15 (14 by 14, and its dark edge), full 32 by 28, she 30 by 22: 28 by 20 was asked. With legs 40 by 36, 54 by 49, 60 by 51.
- **The page**: *"It hums because of its wings. It has tried to stop."* is right.
- Programs: `c96.py`, `t_mosquito96.py`.
