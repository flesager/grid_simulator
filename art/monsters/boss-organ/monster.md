# The Organ

![The Organ](concept.png)

## Idea

A wall of pipes of three widths. Each lets in its own color and shorter ones, and blows its lane.

## Inspiration

The instrument, and what pipes do to waves. Ours: the organ of a ship that sank, grown into the rock, a beam of her hull across it; the color read in the width of a mouth; two keys that go down by themselves. A ghost ship with an organ is known from a series of films, played by a captain: here there is no one, no ship to be seen, and no skull.

## Fight

- **Movement**: none: it holds the long wall.
- **Attack**: short tunes: the pipes about to blow glow in turn, 0.9 s ahead, then a lane of 36 cells is struck, wall to wall.
- **Weak points**: seven reeds, at the bottom of their pipes, bare for 3 s after a pipe has blown: **blue**, 10 cells wide; **green**, 20; **red**, 40.
- **Stages**: 1, three notes, one lane at a time. 2, two reeds of each color gone, chords. 3, a blue lip narrows the broad pipes: break it first.
- **What the player must understand**: the width of the mouth says the color.

## To integrate it

- **Solid**: the white case with its seven hollows. The fronts of the pipes above, the beam and the keys are drawn only, in the rock.
- The lit pipe is the bright one; the others are duller.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them.

![The Organ](shape.png) ![A lip](shape-lip.png)

- `shape.txt`: **234 by 58** cells, exactly symmetrical, front downward, its back to the wall.
- `shape-lip.txt`: **40 by 14**: the two blue halves that narrow a broad mouth, later in the fight.

Cut by the game's own `drawing.rs`, in a private copy: the first loads.

| Piece | Letter | Within | Role |
|---|---|---|---|
| reeds 1, 4, 7, narrow | `b` | (9, 13, 23, 40), (110, 13, 124, 40), (211, 13, 225, 40) | core |
| reeds 2, 6, middle | `g` | (32, 13, 52, 40), (182, 13, 202, 40) | core |
| reeds 3, 5, broad | `r` | (61, 13, 101, 40), (133, 13, 173, 40) | core |
| case | `#` | all | armor |

- **Each reed** fills the bottom of its pipe: 14, 20 and 40 wide, 24 long with its tongue. Open in front along all its width, 31 cells from the mouth at its root, 18 at its tip. Shut from everywhere else.
- **Blue pipes are 14 wide**, not 10 as in the catalogue: a target of 10 would have been under all others. Measured there: at 14, a little green gets in too (2.4 against 5): it does nothing to blue.
- **Lips**: laid at (61, 44) and (133, 44), their last row on the last row of the case. 14 wide each, 12 cells between them: only blue goes through. One `apart()` piece for each half, or both as one limb that shuts the reed behind.
- **What comes off**: a reed, alone: its pipe is dead, and blows no more. The lips by themselves.
- **Middles of the lanes**, by column: 16, 42, 81, 117, 153, 192, 218. A lane as wide as its pipe and 11 more on each side: 36, 42, 62.

**Nothing moves.** `necks: true` is what puts a trunk against a wall today: the Organ needs the same place, and a wall 250 long.

**What is missing in the kit**

- **A body on a wall, longer than 130**: `render.py` says so too, on purpose.
- **A lane from a place of the body**, not from its pivot: `Ground::Lane` has `beside`: from the middle, 117, that gives -101, -75, -36, 0, 36, 75, 101. It may be enough.
- **A tune**: which pipes blow, in what order, and which stays open after. As the millstones of the Sampo: `open` for one step.
- **The fronts of the pipes**, drawn in the rock above, not in the shape: without them it is a wall with arches, no organ. Seven groups, over their pipes: 1 pipe 34 high, 2 of 46, 3 of 64 (the middle one 8 higher than its neighbors), 1 of 38, and back; pointed tops, a lip 12 cells above the case; tones of the rock, never white. As in `target/design/bosses21-shapes-3.png`.
- The pipe about to blow glows: `warns` lights the whole boss, here one reed.

**Changed from the concept**: no beam, no weed, no barnacles; pipes 2 to 4 cells wider.
