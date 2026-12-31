# The Silence

![The Silence](concept.png)

## Idea

Answer yourself.

## Inspiration

Nobody's: *it is what is there when nobody answers*. Nothing had to be checked. It takes its look from this game alone: the thin gray strokes in broken rings of `art/intro/2.svg` and `5.svg`, and the hush of its land.

**Kept away from.** Works under copyright have silent monsters, nothings that eat a world, and small dark hollow heroes: *no figure at all here*, no cloak, no mask, no pale face, no horns, no hands, no eyes. What is left in the middle is a bowl with a rim, thicker on the side it leans to. (Drawn twice again: with rings too even it looked like an eye; its own heart, with a dent on top, looked like a mouth.)

## Fight

As in `target/design/bosses12.md`. In short:

- **It has no body.** The room is dark, with strokes in rings round its middle. `room-act-1.png`, `room-act-2.png` and `room-act-3.png` show it *in its true proportions*, 384 by 288.
- **Four hearts**, each a hollow in the strokes, that bend round it, from the start. Asleep (`heart-*`): dark inside, *its edge and its sign alone in its color*. Lit (`heart-*-lit`): full of it, a white rim all round, so that nothing hits it any more. When it goes out, the first file again.
- **Act 1**, `room-act-1.png`: blue is lit. Blue was said, so red goes by: two broad ways, from Echo's clear place to the heart.
- **Act 2**, `room-act-2.png`: four within ten seconds, and the dark draws back. In the middle, `edge` first, half a second; then `looked-at`, for the six seconds. *The ring that empties is round Echo*, 13 cells from it, white, from the top.
- **Act 3**, `room-act-3.png`: Echo in two, each with a clear place; blue and red across from each other. Dots between the two, as in 99.
- **The last note**: `listens`, for the two seconds that both keys are held: its rim opens in front, and the strokes in it stand up, four fine ones, two broad: *the two ways of its own hush, for both voices at once*. It was never seen before.

## Level

100, the last, large: the rule of its land over a whole room, and all that nine levels have taught about answering.

## Letters and colors

- `b`, `g`, `r`, `v` a heart; `#` the rim of a heart that is lit, the rim and strokes of the small thing; `o` dark.
- **Four outlines**, for who sees no color: a splinter, with corners; a leaf, saw-edged, with a stem; a coal, a lump; a hollow, smooth.
- **Asleep and lit differ without color too**: dark with a bright edge, bright with a white one.
- **Without color**: blue, five thin lines; green, three bars; red, two wide bars; **violet, a single one, the widest**: one more wave gone each time, as in the sign (3, 2, 1, a half). What is gone, a sewn or mended place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 90.

![Its rim](shape-edge.png) ![Looked at](shape-looked-at.png) ![It listens](shape-listens.png) ![Blue](shape-heart-blue.png) ![Lit](shape-heart-blue-lit.png) ![Red](shape-heart-red.png) ![Lit](shape-heart-red-lit.png) ![Green](shape-heart-green.png) ![Lit](shape-heart-green-lit.png) ![Violet](shape-heart-violet.png) ![Lit](shape-heart-violet-lit.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 58 by 53 | (29, 27) | for the book and the door: the same as `shape-looked-at` |
| `shape-edge` | 58 by 53 | (29, 27) | act 2, the dark has just drawn back: its rim in five pieces |
| `shape-looked-at` | 58 by 53 | (29, 27) | act 2, it draws together and tilts: whole rim |
| `shape-listens` | 58 by 53 | (29, 27) | the last note: open in front, four fine ways, two broad ones |
| `shape-heart-blue` | 26 by 22 | (13, 11) | a splinter of the ice of the North, asleep. `b` (2, 2, 24, 20), 22 by 18: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-heart-blue-lit` | 26 by 22 | (13, 11) | lit. `b` (2, 2, 24, 20), 22 by 18: under what is before it, 10 % at most |
| `shape-heart-red` | 34 by 26 | (17, 13) | a coal from the forge, asleep. `r` (2, 2, 32, 24), 30 by 22: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-heart-red-lit` | 34 by 26 | (17, 13) | lit. `r` (2, 2, 32, 24), 30 by 22: under what is before it, 10 % at most |
| `shape-heart-green` | 28 by 25 | (14, 13) | a leaf, asleep. `g` (3, 2, 27, 22), 24 by 20: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-heart-green-lit` | 28 by 25 | (14, 13) | lit. `g` (3, 2, 27, 22), 24 by 20: under what is before it, 10 % at most |
| `shape-heart-violet` | 44 by 22 | (22, 11) | a hollow, its own, asleep. `v` (2, 2, 42, 20), 40 by 18: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-heart-violet-lit` | 44 by 22 | (22, 11) | lit. `v` (2, 2, 42, 20), 40 by 18: under what is before it, 10 % at most |

## Joints and centers

- Every point is the middle. Hearts at (-130, -84) blue, (130, -84) red, (-130, 84) green, (130, 84) violet from the middle of the room, in acts 1 and 2; in act 3 blue (-130, -84), red (130, 84), green (0, -96) and violet (-130, 84), as `room-act-3.png`: *a proposal*, the text only says that blue and red are across.
- It tilts 17 degrees to one side in `looked-at` and 9 to the other in `listens`: turn it toward Echo, slowly, and no more.

### The dark, for the program

| | |
|---|---|
| Ground | (2, 2, 4) all over; the clear place round Echo (18, 19, 28), 24 round, a thin rim (201, 204, 216), 0.7 wide, 0.75 strong |
| Strokes | (125, 130, 152), 1.0 wide, 0.36 to 0.6 strong, by lot. **Rings 8 apart**, the first 14 from the middle, ellipses of 1 to 0.78; each broken: pieces of 9 to 30 degrees times (60 / radius) to the power 0.4, gaps of 3 to 8 degrees times (60 / radius) to the power 0.6 |
| Round a heart, and round the clear place | each point of a stroke is pushed out: with *d* its distance from the middle of the heart, measured in half sizes of it plus 7 cells, the new distance is the root of (d x d + e to the power (-0.42 x d x d)). Never nearer than 1 |
| A voice swallowed | on that side, within 40 degrees of the shot and 60 cells of Echo, the strokes fade to 0.16 and come back in 2 s: *nothing else*; the wave itself loses its color, red, brown, gray |
| **Open for the small voice** | nine fine ways, 3.0 apart, 0.9 wide, from 3 cells outside the clear place to the heart; none of the strokes in that band of 28 |
| **Open for the big voice** | two broad ones, 18 apart, 6 wide, the same |
| Who shows where | toward the *next heart within 25 degrees of the aim*; if there is none, straight ahead, 90 long |
| A heart that is lit | a round light of its color, 44 by 38, from 0.4 to nothing: the only light in the room |
| The dark draws back | the rings nearest to the middle go first, to 128 from it, in 0.8 s |

### Echo in two, for the program

![Alone, singing, flying at each other, one](echo-halves.png)

In cells of the *game*, not of the drawing (no `SCALE`), front up, right and back positive, as in `echo.rs`: outline 0.4 round all, eyes shut when it sings, mouth 1.35 as large. Color from the mouth to 2.3 (small) or 2.9 (big) behind it.

| | The small one, 7 by 12 | The big one, 9 by 14.5 |
|---|---|---|
| head | (-0.17, -4.80), (1.02, -4.72), (1.61, -3.67), (1.97, -2.31), (1.49, -0.88), (0.03, -0.26), (-1.49, -0.77), (-2.06, -2.11), (-1.80, -3.53), (-1.25, -4.62) | (0.15, -6.48), (1.60, -6.22), (2.41, -4.69), (2.68, -2.89), (1.91, -1.06), (-0.09, -0.41), (-2.04, -1.25), (-2.63, -3.06), (-2.17, -4.89), (-1.37, -6.30) |
| mouth | (0, -4.43), 0.85 round | (0, -5.69), 1.05 round |
| eyes | (-0.86, -1.83), (0.78, -1.88), 0.5 | (-1.04, -2.52), (1.08, -2.47), 0.62 |
| fin, and its mirror | (1.0, 0.4), (3.5, 1.9), (3.3, 3.0), (1.0, 2.4) | (1.4, 0.0), (4.5, 1.9), (4.2, 3.4), (1.3, 2.6) |
| body, right half | (0, -0.8), (1.5, 0.2), (1.3, 2.2), (0, 3.1) | (0, -1.2), (2.0, 0), (1.7, 2.6), (0, 3.6) |
| tail: back, round | (3.6, 1.05), (4.8, 0.8), (5.7, 0.6) | (4.2, 1.3), (5.6, 1.0), (6.7, 0.75) |

They are the two heads of Echo itself, turned straight (22 and -18 degrees). *Beads*: with three hull points or fewer, take them off the small one's tail first: it is the only one that can be hurt.
**Parted**, 1.6 s: the two heads lean apart 14 degrees, then slide to their places. **One again**: they fly at each other, side by side, 4 cells between their middles, then Echo as ever, no flash.

## To integrate it

- It has: the clear place in the dark, strikes, lanes, a voice gone, plates.
- It lacks: the dark as one hush; hearts and their clock; two halves; the layers of the music.
- *The small thing is a body that nothing breaks* (`#` and `o`), or a drawing without a body; Echo should not be stopped by it at the end: I would give it none.
- **The way to the heart is the hint**: in act 1 one sees *where* the voice will go as soon as the other one is said.
- After 40 s without a heart, three fine or one broad stroke *lying* by the next one: ways of the same width, 24 long, in gray (125, 130, 152), 0.8.
- **The page**: nothing to correct.
- Beside the shapes: `room-act-1`, `-2`, `-3` and `echo-halves`, `.svg` and `.png`; programs `c100.py`, `t_silence96.py`, `v_silence96.py`.
