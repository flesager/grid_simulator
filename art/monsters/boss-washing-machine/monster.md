# The Washing Machine

![The Washing Machine](concept.png)

## Idea

Dry one heap: the load is uneven, and it knocks itself over.

## Inspiration

The wash-house of any village, and the first machines. **Confirmed**: Jacob Christian Schäffer, pastor of Regensburg, described one: *Die bequeme und höchstvortheilhafte Waschmaschine*. The title page says **1766**, the book came out in February **1767**: both years are right, 1767 may stay. It was a wooden *tub*, its washing stirred by a crank; about sixty are said to have been built. **Not the first**: an English patent for a washing machine is of 1691, a drawing was printed in a London magazine in 1752. *So never write "the first"*: "an early one".

Sources: [the book, scanned, Munich](https://epub.ub.uni-muenchen.de/10787/), [Schäffer](https://en.wikipedia.org/wiki/Jacob_Christian_Sch%C3%A4ffer), [washing machines, 1691 and 1752](https://en.wikipedia.org/wiki/Washing_machine).

**For the page of the bestiary**: *nothing to change* ("six thousand loads" and the other sock are ours). In `bosses12.md`, "a barrel with a crank" is better "a tub with a crank".

**Ours**: a tub of staves with three fins, a round lid with a crank, and a face on the lid: two dials and a slot, that is bored, then worried, then dizzy. **Kept away from**: any brand, its knobs, its window and its shape; the living household things of animated films. No soap powder, no name on it.

## Fight

As in `target/design/bosses12.md`. In short:

- **It washes** (`shape`): lid shut, nothing to hit. The floor turns: 40 of `slat`, 9 degrees apart; the heaps go with it, the machine does not turn.
- **It spins**: the game draws the boards as one disc. Its body is `shape` still.
- **It stops** (`hangs`): the washing goes to the wall, a ring of `slap`; its lid is thrown back, its face worried: *the next part alone, bare*. Tap in front, hose on the right, motor in front, where the staves have given way.
- **One or two heaps dry** (`heap-dry`): it knocks, then `tipped`, *all that is left bare*: tap and hose on the right, motor in its mouth, to the front. The lid lies on the left and looks dizzy.
- *What is gone is a hole with three strokes.* **The end**: `asleep`, and a last `sock`.

## Level

91, the village: the first of the last ten, a funny one, one thing to understand.

## Letters and colors

- `b` its tap; `g` its hose; `r` its motor; `#` staves, fins, edges; `o` lid, inside, holes.
- While shut, tap and hose are drawn *gray and small*: one learns where they are, and that they cannot be hit now.
- **Wet and dry, without color**: wet is dark, flat, with a broken outline; dry is white, all round lumps, with steam. The shirt, the sheet and the stockings stay the same.
- **The last sock is to be red**: give its `#` cells the red of the game *at the end only*, when nothing is a target any more.
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a dark hole with three strokes in it, that stays in every pose. No dashes and no hollow outline: they mean other things.
- Body, floor and things beside it are white, black and gray in the room as well: *only `b`, `g`, `r` have a color*, from the start.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in the bosses since 41.

![It washes](shape.png) ![Its tap](shape-hangs.png) ![Its hose](shape-hangs-green.png) ![Its motor](shape-hangs-red.png) ![Tipped over](shape-tipped.png) ![Stage 2](shape-tipped-green.png) ![Stage 3](shape-tipped-red.png) ![Asleep](shape-asleep.png) ![Wet](shape-heap-wet.png) ![Wet](shape-heap-wet-2.png) ![Wet](shape-heap-wet-3.png) ![Dry](shape-heap-dry.png) ![Dry](shape-heap-dry-2.png) ![Dry](shape-heap-dry-3.png) ![A sock](shape-sock.png) ![The floor](shape-slat.png) ![At the wall](shape-slap.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 78 by 64 | (39, 34) | it washes, its lid shut |
| `shape-green` | 78 by 64 | (39, 34) | stage 2, the tap gone |
| `shape-red` | 78 by 64 | (39, 34) | stage 3, tap and hose gone |
| `shape-hangs` | 78 by 64 | (39, 34) | it has stopped, its lid back: the tap. `b` (29, 47, 49, 64), 20 by 17: right 53 %, front right 82 %, front 90 %, front left 81 %, left 53 % |
| `shape-hangs-green` | 78 by 64 | (39, 34) | the hose. `g` (49, 17, 74, 37), 25 by 20: behind 72 %, behind right 100 %, right 100 %, front right 83 %, front 44 % |
| `shape-hangs-red` | 78 by 64 | (39, 34) | the motor. `r` (24, 37, 54, 59), 30 by 22: front right 72 %, front 93 %, front left 69 % |
| `shape-tipped` | 78 by 64 | (39, 34) | on its side: all bare. `g` (55, 7, 78, 27), 23 by 20: behind 87 %, behind right 100 %, right 100 %, front right 81 %, behind left 29 %. `b` (56, 32, 75, 49), 19 by 17: behind right 61 %, right 100 %, front right 100 %, front 100 %, front left 35 %. `r` (25, 37, 54, 59), 29 by 22: right 45 %, front right 91 %, front 100 %, front left 72 % |
| `shape-tipped-green` | 78 by 64 | (39, 34) | hose and motor. `g` (55, 7, 78, 27), 23 by 20: behind 87 %, behind right 100 %, right 100 %, front right 100 %, front 83 %, behind left 29 %. `r` (25, 37, 54, 59), 29 by 22: right 100 %, front right 100 %, front 100 %, front left 72 % |
| `shape-tipped-red` | 78 by 64 | (39, 34) | the motor alone. `r` (25, 37, 54, 59), 29 by 22: behind right 34 %, right 100 %, front right 100 %, front 100 %, front left 72 % |
| `shape-asleep` | 78 by 64 | (39, 34) | at the end |
| `shape-heap-wet` | 35 by 34 | (17, 17) | a heap, wet: a shirt on top; stops nothing |
| `shape-heap-wet-2` | 35 by 34 | (17, 17) | a sheet |
| `shape-heap-wet-3` | 35 by 34 | (17, 17) | stockings |
| `shape-heap-dry` | 34 by 34 | (17, 17) | the same, dry: the shirt |
| `shape-heap-dry-2` | 34 by 34 | (17, 17) | the sheet |
| `shape-heap-dry-3` | 34 by 34 | (17, 17) | the stockings |
| `shape-sock` | 12 by 18 | (5, 9) | the sock that flies, its foot to the front |
| `shape-bubble` | 12 by 12 | (6, 6) | a bubble |
| `shape-steam` | 17 by 16 | (8, 9) | steam off a heap; drawn only; three pieces, as it should be |
| `shape-slat` | 10 by 71 | (5, 35) | one board of the floor, from 31 to 104 from the middle, to the front; drawn only |
| `shape-slap` | 44 by 17 | (22, 7) | the washing against the wall, a piece of the ring, 42 long, to the front |

## Joints and centers

- Its point is the middle of the floor; the same in all its poses.
- **Heaps**: their points at 72 from it, a third of a turn apart. `steam` 25 behind the point of a dry one.
- **`slat`**: its point is 67 from the middle.
- When it hops, move the whole drawing: 3 cells, three times. `tipped` needs no turning: it always falls to the front.

## To integrate it

- It has: planted, strikes between two circles, rings, a floor that turns.
- It lacks: the push outward and along; heaps, wet or dry.
- **Sizes**: 55 by 54 without its hose; `tipped` 78 by 58 (70 by 60 said the text), for tap and hose beside it. The spin's circle of 62 still holds all of it.
- **Tap and hose are on the right, so nothing is bare on the left**: *let it stand so that the player is seldom on its left*, or mirror the drawing when the player is on that side as it falls.
- The floor is drawn dull and turns slowly, one turn in 7 s; the boards are far enough apart (9 degrees) not to flicker.
