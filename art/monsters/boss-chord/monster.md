# The Chord

![The Chord](concept.png)

## Idea

Begin with the one that rings longest.

## Inspiration

Any pond in May. Checked: *the bigger the frog, the lower its voice* holds for most kinds, not for all (Gingras and others, 2013; a study in *PeerJ*, 2023, names families where it fails): "small frogs sing high, big ones low" is right as a sentence of a tale. *They fall silent when somebody comes near*: yes, and *as a group*; they feel steps through the ground (P. Narins, Los Angeles, has worked on it), and they take their time before they begin again. **That is our stage 3, and nothing has to be changed.** A sac that swells is a male's: all four are "he", if one ever says it.

**Ours**: four kinds that one tells apart by their outline, one voice each; a sac as a clock. **Kept away from**: the frog of an old arcade game that crosses a road; a green puppet with a collar; a frog on a motorcycle; a choir of frogs in a cartoon film with a song; a singing frog with a hat. *So*: no clothes, no hat, no instrument, no conductor, gray, seen from above, on stones.

## Fight

As in `target/design/bosses12.md`. In short:

- **Four bodies**, one in each corner, *front to the pond*. Tell them apart without color: pads on its toes; two ridges and three spots; bands and two large ears; warts and two glands.
- **Sung to**: from `sits` to `swells`, and its sac goes down by itself: lay `sac-*-1` to `-4` on `sits`, a quarter of its time each. *Its skin is pale: it cannot be hurt while it rings*, and its sign is on it, three lines, three bars, two, one.
- **A sac has emptied, alone**: a wrong note. `gasps`: mouth wide open, eyes round, *its throat bare in front, all of its color*. The same after its tongue.
- **The chord**: `sings`, all four at once, eyes shut, the same part at the same place.
- **All in**: `leaps`.
- **Stage 1**: `violet-sleeps`; it opens its eyes at the start of the second.
- **Stage 3**: `eyes-*` in place of the body; as soon as it is touched, the body again.
- *One is worn out*: it slips off its stone into the wet, one ring on the ground, and sits at the edge of the pond as `sits`, small and gray, until the end: nobody is killed, and **the last chord needs all four**.

## Level

98, large: an order one hears oneself get wrong; after `last_choir`, who speaks first.

## Letters and colors

- `b`, `g`, `r`, `v`: a throat, large, bare; *a sliver on a pale fold, or lines on a pale sac: it can be heard there, not hurt*. `#` edges, eyes, pale skin; `o` coat, holes.
- **Without color**: on a sac the sign is in color on pale; on a throat it is dark on color.
- At the last step the lines of the small one's sac, and the bars of the green one's, are two: three have no room.
- **Without color**: blue, five thin lines; green, three bars; red, two wide bars; **violet, a single one, the widest**: one more wave gone each time, as in the sign (3, 2, 1, a half). What is gone, a sewn or mended place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 90.

![All four](shape.png) ![The small one](shape-blue-sits.png) ![It rings](shape-blue-swells.png) ![It gasps](shape-blue-gasps.png) ![Green](shape-green-sings.png) ![Red](shape-red-swells.png) ![It gasps](shape-red-gasps.png) ![The toad sleeps](shape-violet-sleeps.png) ![It rings](shape-violet-swells.png) ![The chord](shape-violet-sings.png) ![In the air](shape-green-leaps.png) ![The pond](shape-pond.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 124 by 108 | (60, 45) | all four, close together: for the book and the door only. `r` (84, 41, 110, 46), 26 by 5: under what is before it, 10 % at most. `r` (84, 50, 110, 55), 26 by 5: under what is before it, 10 % at most. `v` (15, 55, 55, 63), 40 by 8: under what is before it, 10 % at most |
| `shape-blue-sits` | 32 by 60 | (16, 33) | a tree frog, at rest |
| `shape-blue-swells` | 32 by 60 | (16, 33) | it rings |
| `shape-blue-gasps` | 32 by 60 | (16, 33) | a wrong note is over: its throat bare. `b` (7, 44, 25, 60), 18 by 16: behind right 24 %, right 88 %, front right 100 %, front 100 %, front left 95 %, left 81 %, behind left 25 % |
| `shape-blue-sings` | 32 by 60 | (16, 33) | the chord: eyes shut, its throat bare. `b` (7, 44, 25, 60), 18 by 16: behind right 24 %, right 88 %, front right 100 %, front 100 %, front left 95 %, left 81 %, behind left 25 % |
| `shape-blue-leaps` | 32 by 60 | (16, 33) | in the air |
| `shape-sac-blue-1` | 20 by 17 | (10, 0) | its sac alone, step 1 of 4 |
| `shape-sac-blue-2` | 20 by 17 | (10, 0) | its sac alone, step 2 of 4 |
| `shape-sac-blue-3` | 20 by 17 | (10, 0) | its sac alone, step 3 of 4 |
| `shape-sac-blue-4` | 20 by 17 | (10, 0) | its sac alone, step 4 of 4 |
| `shape-eyes-blue` | 18 by 6 | (9, 3) | by night: its eyes alone; drawn only |
| `shape-green-sits` | 40 by 72 | (20, 39) | a pond frog, at rest |
| `shape-green-swells` | 40 by 72 | (20, 39) | it rings |
| `shape-green-gasps` | 40 by 72 | (20, 39) | a wrong note is over: its throat bare. `g` (8, 52, 32, 71), 24 by 19: right 84 %, front right 100 %, front 100 %, front left 100 %, left 89 %, behind left 20 % |
| `shape-green-sings` | 40 by 72 | (20, 39) | the chord: eyes shut, its throat bare. `g` (8, 52, 32, 71), 24 by 19: right 84 %, front right 100 %, front 100 %, front left 100 %, left 89 %, behind left 20 % |
| `shape-green-leaps` | 40 by 72 | (20, 39) | in the air |
| `shape-sac-green-1` | 24 by 22 | (12, 0) | its sac alone, step 1 of 4 |
| `shape-sac-green-2` | 24 by 22 | (12, 0) | its sac alone, step 2 of 4 |
| `shape-sac-green-3` | 24 by 22 | (12, 0) | its sac alone, step 3 of 4 |
| `shape-sac-green-4` | 24 by 22 | (12, 0) | its sac alone, step 4 of 4 |
| `shape-eyes-green` | 20 by 6 | (10, 3) | by night: its eyes alone; drawn only |
| `shape-red-sits` | 54 by 87 | (27, 44) | a bullfrog, at rest |
| `shape-red-swells` | 54 by 87 | (27, 44) | it rings. `r` (14, 66, 40, 71), 26 by 5: under what is before it, 10 % at most. `r` (14, 75, 40, 80), 26 by 5: under what is before it, 10 % at most |
| `shape-red-gasps` | 54 by 87 | (27, 44) | a wrong note is over: its throat bare. `r` (12, 60, 42, 81), 30 by 21: right 86 %, front right 100 %, front 100 %, front left 100 %, left 86 % |
| `shape-red-sings` | 54 by 87 | (27, 44) | the chord: eyes shut, its throat bare. `r` (12, 60, 42, 81), 30 by 21: right 86 %, front right 100 %, front 100 %, front left 100 %, left 86 % |
| `shape-red-leaps` | 54 by 87 | (27, 44) | in the air |
| `shape-sac-red-1` | 34 by 29 | (17, 0) | its sac alone, step 1 of 4. `r` (4, 8, 30, 13), 26 by 5: under what is before it, 10 % at most. `r` (4, 17, 30, 23), 26 by 6: under what is before it, 10 % at most |
| `shape-sac-red-2` | 34 by 29 | (17, 0) | its sac alone, step 2 of 4. `r` (5, 7, 29, 12), 24 by 5: under what is before it, 10 % at most. `r` (5, 15, 29, 20), 24 by 5: under what is before it, 10 % at most |
| `shape-sac-red-3` | 34 by 29 | (17, 0) | its sac alone, step 3 of 4 |
| `shape-sac-red-4` | 34 by 29 | (17, 0) | its sac alone, step 4 of 4 |
| `shape-eyes-red` | 28 by 6 | (14, 3) | by night: its eyes alone; drawn only |
| `shape-violet-sits` | 70 by 97 | (35, 43) | a toad, at rest. `v` (23, 61, 48, 66), 25 by 5: front 24 % |
| `shape-violet-swells` | 70 by 97 | (35, 43) | it rings. `v` (15, 75, 55, 83), 40 by 8: under what is before it, 10 % at most |
| `shape-violet-gasps` | 70 by 97 | (35, 43) | a wrong note is over: its throat bare. `v` (15, 61, 55, 81), 40 by 20: right 80 %, front right 100 %, front 100 %, front left 100 %, left 80 % |
| `shape-violet-sings` | 70 by 97 | (35, 43) | the chord: eyes shut, its throat bare. `v` (15, 61, 55, 81), 40 by 20: right 80 %, front right 100 %, front 100 %, front left 100 %, left 80 % |
| `shape-violet-leaps` | 70 by 97 | (35, 43) | in the air. `v` (23, 61, 48, 66), 25 by 5: front 24 % |
| `shape-violet-sleeps` | 70 by 97 | (35, 43) | stage 1: it sleeps. `v` (23, 61, 48, 66), 25 by 5: front 24 % |
| `shape-sac-violet-1` | 46 by 38 | (23, 0) | its sac alone, step 1 of 4. `v` (3, 16, 43, 24), 40 by 8: under what is before it, 10 % at most |
| `shape-sac-violet-2` | 46 by 38 | (23, 0) | its sac alone, step 2 of 4. `v` (5, 14, 41, 21), 36 by 7: under what is before it, 10 % at most |
| `shape-sac-violet-3` | 46 by 38 | (23, 0) | its sac alone, step 3 of 4. `v` (8, 11, 38, 17), 30 by 6: under what is before it, 10 % at most |
| `shape-sac-violet-4` | 46 by 38 | (23, 0) | its sac alone, step 4 of 4. `v` (12, 8, 35, 13), 23 by 5: right 20 % |
| `shape-eyes-violet` | 38 by 8 | (19, 4) | by night: its eyes alone; drawn only |
| `shape-pond` | 46 by 43 | (23, 21) | the pond, still, a moon in it: it holds a charge; drawn only |
| `shape-pond-rippled` | 46 by 43 | (23, 21) | rippled: its charge has been taken; drawn only |
| `shape-tongue-tip` | 12 by 16 | (6, 8) | the end of a tongue, to the front |
| `shape-tongue-piece` | 8 by 12 | (4, 6) | behind it, 12 long: repeat it |

## Joints and centers

- The point of a frog is the middle of its back. **Its chin, where a sac is laid and the tongue starts**: blue 8, green 10, red 14, violet 16 in front of the point for the sac; the tongue 13, 15, 18, 21.
- The point of `eyes-*` lies in front of the frog's: blue 6, green 7, red 9, violet 11.
- On the ground a stone under each, drawn by the game: 38 by 30, 48 by 40, 66 by 54, 86 by 72, dark (42, 44, 54), its edge (109, 112, 128), 1.2 wide.

## To integrate it

- It has: bodies that sit, rings, lanes, leaps, night, parts that hold a note.
- It lacks: four times to ring; a well in a boss's room.
- **Changed from the text**: *a sac that rings is pale, not of its color*. A round red ball that nothing can break would be fired at.
- **Sizes**, toes and all: blue 32 by 29, green 40 by 33, red 54 by 40, violet 70 by 46 (24, 32, 44 and 60 are their bodies); with a full sac 39, 48, 62 and 76 deep. The toad with its sac reaches 54 in front of its point: *from its corner, 132 and 88 from the middle, that leaves free water between it and the pond*.
- Targets: 18 by 16, 24 by 19, 30 by 21, 40 by 20: a row or two over what was asked. Open from the front and both sides.
- In `gasps` and `sings` its front to the pond; if the player stands elsewhere, let it turn 45 degrees at most, the sac would touch its feet otherwise.
- **The page**: nothing to correct.
- Programs: `c98.py`, `t_chord96.py`.
