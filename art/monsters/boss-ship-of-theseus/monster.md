# The Ship of Theseus

![The Ship of Theseus](concept.png)

## Idea

A plank in the air belongs to neither ship. Hit it there.

## Inspiration

**Confirmed**, Plutarch, *Life of Theseus*, 23, read in English: "the thirty-oared ship ... was kept by the Athenians up to the time of Demetrius Phalereus. They constantly removed the decayed part of her timbers, and renewed them with sound wood", and the philosophers argued, some that it remained the same, others that it did not. (Demetrius ruled Athens from 317 to 307 before our era: "for centuries" is right, *if one believes in Theseus*.) **Confirmed**: Thomas Hobbes added the second ship, built of the old planks kept one by one: *De Corpore*, part 2, chapter 11; in Latin 1655, in English 1656. He found it absurd that both should be the same one.

Sources: [Plutarch, the whole book](https://www.gutenberg.org/ebooks/14033), [Hobbes's passage, explained](https://faculty.washington.edu/smcohen/320/theseus.html), [both](https://en.wikipedia.org/wiki/Ship_of_Theseus).

**For the page of the bestiary**: *nothing to change*. The cat and her cushion are ours.

**Ours**: two open hulls on runners, that lie in the sand like the bones of a fish; the swan's neck and the fan behind, the eyes on the bow, are things of many old Greek ships, on pots. One ship has her eyes open, the other shut. **Kept away from**: novels and films that carry this name; pirates, their flag, their ships and their captains. *Thirty oars are too many to draw: there are eight.*

## Fight

As in `target/design/bosses12.md`. In short:

- **Both ships are whole bodies without planks**: `first` and `second`, `-oars-up` for the broadside, `-keelson` for stage 3. *Every plank is a piece of its own*, laid on them: six places, the same on both ships (see below). `shape` shows the first one with all six.
- **She fires** from the side of the room: her oars go up there. *The gap is where a plank is missing.*
- **A plank that comes loose** is `plank-*-flies`, then `-2`, `-3`, `-4`, an eighth of a turn each, and the same four again: *one turn in 1.2 s*, 0.15 s each, and its bars can still be read. A shadow under it, that falls behind, says it is high.
- **It is nailed on again**: `-worn`, one dark clamp; the second time `-worn-2`, two. *So one sees how often it has been over.* `nail` for the ring.
- **Both at once**: turn the ship by a quarter, her bow to the front.
- **Stage 3**: no plank anywhere: `first-keelson` and `second-keelson`, one strength.
- **The end**: `crew` on both sides, then `crew-laughs`, one before the others; the two keels become `table`; the `cat` has not moved.

## Level

95, the City under the Sand, large: a fight of movement, the only one of the ten where nothing is ever shut.

## Letters and colors

- `b`, `g`, `r` a plank, or her keelson, red; `#` keel, ribs, oars, mast; `o` decks, clamps, lines.
- Between the ribs there is *nothing*: the sand shows, and waves go through.
- **The two ships without color**: a swan's neck and round open eyes; a fan, a patch and shut eyes.
- The three planks have three outlines as well: the blue one with pointed ends, the green one with a hollow in each end, the red one large, with two.
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a dark hole with three strokes in it, that stays in every pose. No dashes and no hollow outline: they mean other things.
- Body, floor and things beside it are white, black and gray in the room as well: *only `b`, `g`, `r` have a color*, from the start.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in the bosses since 41.

![The first ship](shape.png) ![Without planks](shape-first.png) ![Oars up](shape-first-oars-up.png) ![Her keelson](shape-first-keelson.png) ![The second](shape-second.png) ![Oars up](shape-second-oars-up.png) ![Her keelson](shape-second-keelson.png) ![Blue](shape-plank-blue.png) ![Worn](shape-plank-blue-worn.png) ![Green](shape-plank-green.png) ![Worn twice](shape-plank-green-worn-2.png) ![Red](shape-plank-red.png) ![In the air](shape-plank-red-flies-2.png) ![A nail](shape-nail.png) ![They look](shape-crew.png) ![They laugh](shape-crew-laughs.png) ![The cat](shape-cat.png) ![A table](shape-table.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 130 by 74 | (65, 37) | the first ship with all her planks: for the book, the door, and the places. `r` (52, 12, 80, 34), 28 by 22: behind 89 %, behind right 32 %, behind left 35 %. `g` (84, 14, 107, 34), 23 by 20: behind 83 %, behind right 31 %, behind left 21 %. `b` (27, 16, 47, 33), 20 by 17: behind 95 %, behind left 26 %. `r` (51, 41, 81, 62), 30 by 21: front right 30 %, front 83 %, front left 37 %. `g` (84, 41, 107, 60), 23 by 19: front right 29 %, front 83 %, front left 21 %. `b` (27, 42, 47, 58), 20 by 16: front 95 %, front left 22 % |
| `shape-first` | 130 by 74 | (65, 37) | the first ship, without planks; armor |
| `shape-first-oars-up` | 130 by 74 | (65, 37) | her oars up, on the side of the room |
| `shape-first-keelson` | 130 by 74 | (65, 37) | stage 3: her keelson bare. `r` (51, 26, 81, 48), 30 by 22: behind 83 %, front 83 % |
| `shape-second` | 130 by 74 | (65, 37) | the second ship; armor |
| `shape-second-oars-up` | 130 by 74 | (65, 37) | her oars up, on the side of the room |
| `shape-second-keelson` | 130 by 74 | (65, 37) | stage 3: her keelson bare. `r` (51, 26, 81, 48), 30 by 22: behind 83 %, front 83 % |
| `shape-plank-blue` | 22 by 22 | (11, 11) | a blue plank, 20 by 16, new; its bars run along the ship. `b` (1, 2, 21, 20), 20 by 18: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-blue-worn` | 22 by 22 | (11, 11) | nailed on once more. `b` (1, 2, 21, 20), 20 by 18: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-blue-worn-2` | 22 by 22 | (11, 11) | and once more. `b` (1, 2, 21, 20), 20 by 18: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-blue-flies` | 22 by 22 | (11, 11) | in the air. `b` (1, 2, 21, 20), 20 by 18: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-blue-flies-2` | 22 by 22 | (11, 11) | 45 degrees on. `b` (0, 0, 22, 22), 22 by 22: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-blue-flies-3` | 22 by 22 | (11, 11) | 90 degrees. `b` (2, 1, 20, 21), 18 by 20: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-blue-flies-4` | 22 by 22 | (11, 11) | 135 degrees. `b` (0, 0, 22, 22), 22 by 22: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-green` | 28 by 28 | (14, 14) | a green plank, 22 by 18, new; its bars run along the ship. `g` (2, 4, 26, 24), 24 by 20: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-green-worn` | 28 by 28 | (14, 14) | nailed on once more. `g` (2, 4, 26, 24), 24 by 20: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-green-worn-2` | 28 by 28 | (14, 14) | and once more. `g` (2, 4, 26, 24), 24 by 20: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-green-flies` | 28 by 28 | (14, 14) | in the air. `g` (2, 4, 26, 24), 24 by 20: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-green-flies-2` | 28 by 28 | (14, 14) | 45 degrees on. `g` (0, 0, 28, 28), 28 by 28: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-green-flies-3` | 28 by 28 | (14, 14) | 90 degrees. `g` (4, 2, 24, 26), 20 by 24: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-green-flies-4` | 28 by 28 | (14, 14) | 135 degrees. `g` (0, 0, 28, 28), 28 by 28: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-red` | 34 by 34 | (17, 17) | a red plank, 28 by 20, new; its bars run along the ship. `r` (3, 6, 31, 28), 28 by 22: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-red-worn` | 34 by 34 | (17, 17) | nailed on once more. `r` (3, 6, 31, 28), 28 by 22: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-red-worn-2` | 34 by 34 | (17, 17) | and once more. `r` (3, 6, 31, 28), 28 by 22: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-red-flies` | 34 by 34 | (17, 17) | in the air. `r` (3, 6, 31, 28), 28 by 22: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-red-flies-2` | 34 by 34 | (17, 17) | 45 degrees on. `r` (0, 0, 34, 34), 34 by 34: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-red-flies-3` | 34 by 34 | (17, 17) | 90 degrees. `r` (6, 3, 28, 31), 22 by 28: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-plank-red-flies-4` | 34 by 34 | (17, 17) | 135 degrees. `r` (0, 0, 34, 34), 34 by 34: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-nail` | 8 by 13 | (4, 7) | a nail, its point to the front |
| `shape-tracks` | 41 by 23 | (20, 13) | what the runners leave, 40 long: repeat it; drawn only; in pieces, as it should be |
| `shape-crew` | 100 by 18 | (50, 7) | one crew, six shadows; drawn only, twice for twelve; in pieces |
| `shape-crew-laughs` | 100 by 18 | (50, 7) | the same, laughing |
| `shape-cat` | 24 by 19 | (12, 9) | the cat on her cushion; drawn only |
| `shape-table` | 104 by 32 | (52, 16) | both keels, a table, at the end; drawn only |

## Joints and centers

- The point of a ship is the middle of her keel, in all her drawings.
- **The six places**, from that point, bow to the right: blue (-28, 12) and (-28, -12); red (1, 14) and (1, -14); green (30, 13) and (30, -13). *A plank flies to the place of its color on the other ship*, the one on that ship's side of the room.
- A rib stands between two places, 3 cells: planks never touch.
- **Along the walls**: the first with her bow to the right; the second is turned by 180 degrees, so that both have the room to their front and sail opposite ways.
- The cat's point on the after deck of the first: (-49, -6), at 0.6 of its size; full size at the end. The keelson's point is (1, 0) from the ship's.

## To integrate it

- It has: sails (Naglfar), fans, lanes, two bodies, a part that comes later.
- It lacks: planks that fly and are parts again; wear that is kept.
- **Changed: drawn side on.** The front of the drawing is the side to the room, not her bow: she sails sideways to the player nearly all the time. For the crossing, turn her.
- **Sizes**: 130 by 48, *without her oars*; with them 130 by 74. **Give the oars no body**: all cells more than 24 from the keel are only drawn. There is one drawing of 130 by 110 at most in the tools, and she fits.
- *A plank is bare to the room, or to the wall, never along the ship*: the ribs stand beside it. From aslant about a third of it. In the air it is bare on all sides: *that is one more reason to wait for it*.
- **The planks on the side of the wall** can only be hit from between ship and wall. At 0.4, with the keel 48 from the wall, 24 are free: enough for a ship of 6, but it is a trap when she shoves. *Look at it in the first trial*: if nobody goes there, let her turn round after each crossing.
- With no planks one sees a fish's bones. That is meant: the sea has left.
