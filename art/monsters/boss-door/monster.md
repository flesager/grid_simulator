# The Door

![The Door](concept.png)

## Idea

Do what one does with a door.

## Inspiration

This game, whose doors all wait for their colors; and the painted fronts of a fair, with props behind. No fact of the page had to be checked.

**To know**: at the end it falls flat, and *one stands where the opening was*. That is an old stage trick, and its most famous form is in a silent film: Buster Keaton under the front of a house, in *Steamboat Bill, Jr.* (1928); he had done smaller ones in *Back Stage* (1919) and *One Week* (1920). A trick of the stage belongs to nobody, and here it is a door, from above, without a man or a window: *I would keep it, as a bow to him*. If one wants to be free of any likeness, let it fall backward, away from one: the same drawing, turned round.

**Ours**: a door that walks, with its lamps as a lock and its bolts behind; its mat for a tongue. **Kept away from**: a film's doors that stand alone in a hall with *one lamp on top*, that lead to children's rooms (ours has no lamp above, no colors, no panel with flowers, and leads nowhere); a talking door handle or knocker with a face of well-known films: *it has no face at all*, no eye, no nose; the castle doors with an eye of old games.

## Fight

As in `target/design/bosses12.md`. In short:

- **It wants its lamps** (`shape-shut`, `-2` to walk). Four bodies laid on it: `lamp-*` lit, `lamp-*-out` once set, `lamp-*-boarded` as long as the stage does not ask for it: *stage 1, green and violet are boarded up; stage 2, violet*. A lamp set stays set.
- **All set: it opens** (`shape-open`), leaves to the front, 30 clear between them, 44 between the posts. *Nothing of it is over the way.*
- **Gone through**: the same file; its hoods have sprung open and all its bolts stand bare behind.
- **It bites**: `shape-bites`, teeth on its leaves and its sill, mat out. Then `shape-askew`: *the next bolt sticks out in front, between the leaves*.
- **It slams**: `shape-draws-back`, then `shape-shut`, seven `splinter`.
- **"Closed"**: `bar-piece`, 24 long, repeated from wall to wall, a `bar-foot` at each end. No letters: stripes.
- **The end**: `shape-fallen`, drawn only, laid so that the opening is round Echo.

## Level

97: what one did ninety-six times without a thought. Its rule is the one of its land (a hush, two answers), its joke the one of the fair.

## Letters and colors

- `b`, `g`, `r`, `v` lamps and bolts; `#` edges, hinges, handles, teeth, feet; `o` boards, holes.
- **Lamps are rounder than bolts**, and always in front. Set: a pale dot on dark; boarded: a cross.
- Along its lintel no letters, and none on the bar.
- **Without color**: blue, five thin lines; green, three bars; red, two wide bars; **violet, a single one, the widest**: one more wave gone each time, as in the sign (3, 2, 1, a half). What is gone, a sewn or mended place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 90.

![Shut, four lamps](shape.png) ![It bites](shape-bites.png) ![Askew](shape-askew.png) ![Stage 3](shape-askew-red.png) ![It draws back](shape-draws-back.png) ![Open, from behind](shape-open.png) ![Stage 2](shape-open-green.png) ![A lamp](shape-lamp-violet.png) ![Set](shape-lamp-violet-out.png) ![Not yet](shape-lamp-violet-boarded.png) ![Closed](shape-bar-piece.png) ![Flat](shape-fallen.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 128 by 66 | (64, 33) | whole, all four lamps lit: for the book and the door. `b` (44, 42, 61, 60), 17 by 18: front right 72 %, front 100 %, front left 95 %. `g` (65, 42, 86, 63), 21 by 21: front right 79 %, front 100 %, front left 79 %. `r` (5, 43, 34, 63), 29 by 20: front right 100 %, front 100 %, front left 100 %, left 85 %, behind left 32 %. `v` (89, 43, 124, 61), 35 by 18: behind right 31 %, right 89 %, front right 100 %, front 100 %, front left 81 % |
| `shape-shut` | 128 by 66 | (64, 33) | shut; stage 1 |
| `shape-shut-green` | 128 by 66 | (64, 33) | stage 2, an empty hasp |
| `shape-shut-red` | 128 by 66 | (64, 33) | stage 3, two empty hasps |
| `shape-shut-2` | 128 by 66 | (64, 33) | the second step of its walk |
| `shape-bites` | 128 by 66 | (64, 33) | it bites; stage 1 |
| `shape-bites-green` | 128 by 66 | (64, 33) | stage 2, an empty hasp |
| `shape-bites-red` | 128 by 66 | (64, 33) | stage 3, two empty hasps |
| `shape-askew` | 128 by 66 | (64, 33) | after a bite, the next bolt in front. `b` (54, 44, 75, 61), 21 by 17: right 29 %, front right 73 %, front 95 %, front left 87 %, left 53 % |
| `shape-askew-green` | 128 by 66 | (64, 33) | stage 2, an empty hasp. `g` (52, 44, 78, 64), 26 by 20: right 45 %, front right 76 %, front 92 %, front left 92 %, left 65 % |
| `shape-askew-red` | 128 by 66 | (64, 33) | stage 3, two empty hasps. `r` (49, 44, 80, 66), 31 by 22: right 68 %, front right 88 %, front 97 %, front left 100 %, left 86 % |
| `shape-draws-back` | 128 by 66 | (64, 33) | before it slams; stage 1 |
| `shape-draws-back-green` | 128 by 66 | (64, 33) | stage 2, an empty hasp |
| `shape-draws-back-red` | 128 by 66 | (64, 33) | stage 3, two empty hasps |
| `shape-open` | 128 by 66 | (64, 33) | open, its bolts bare behind; stage 1. `g` (24, 0, 43, 23), 19 by 23: behind 100 %, behind right 100 %, behind left 54 %. `r` (89, 2, 120, 23), 31 by 21: behind 100 %, behind right 100 %, right 95 %, front right 27 %, behind left 100 %. `b` (4, 4, 21, 23), 17 by 19: behind 94 %, behind right 45 %, front left 50 %, left 95 %, behind left 100 % |
| `shape-open-green` | 128 by 66 | (64, 33) | stage 2, an empty hasp. `g` (23, 0, 43, 23), 20 by 23: behind 100 %, behind right 100 %, left 83 %, behind left 100 %. `r` (89, 2, 120, 23), 31 by 21: behind 100 %, behind right 100 %, right 95 %, front right 27 %, behind left 100 % |
| `shape-open-red` | 128 by 66 | (64, 33) | stage 3, two empty hasps. `r` (89, 2, 120, 23), 31 by 21: behind 100 %, behind right 100 %, right 95 %, front right 27 %, left 81 %, behind left 100 % |
| `shape-lamp-blue` | 20 by 18 | (10, 9) | lit. `b` (1, 0, 19, 17), 18 by 17: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-lamp-blue-out` | 20 by 18 | (10, 9) | set |
| `shape-lamp-blue-boarded` | 20 by 18 | (10, 9) | not yet |
| `shape-lamp-green` | 24 by 20 | (12, 10) | lit. `g` (1, 0, 23, 20), 22 by 20: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-lamp-green-out` | 24 by 20 | (12, 10) | set |
| `shape-lamp-green-boarded` | 24 by 20 | (12, 10) | not yet |
| `shape-lamp-red` | 30 by 20 | (15, 10) | lit. `r` (0, 0, 29, 20), 29 by 20: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-lamp-red-out` | 30 by 20 | (15, 10) | set |
| `shape-lamp-red-boarded` | 30 by 20 | (15, 10) | not yet |
| `shape-lamp-violet` | 36 by 18 | (18, 9) | lit. `v` (1, 0, 35, 18), 34 by 18: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-lamp-violet-out` | 36 by 18 | (18, 9) | set |
| `shape-lamp-violet-boarded` | 36 by 18 | (18, 9) | not yet |
| `shape-bar-piece` | 26 by 20 | (13, 10) | the barrier, 24 long: repeat it |
| `shape-bar-foot` | 14 by 24 | (7, 12) | its foot |
| `shape-splinter` | 6 by 14 | (3, 7) | a splinter |
| `shape-scrap` | 24 by 6 | (12, 3) | a scrap of hush, 24 by 6; drawn only |
| `shape-fallen` | 120 by 111 | (60, 61) | the end, flat, its props; drawn only |

## Joints and centers

- Its point is the middle of its frame, 9 cells behind the front of the posts. Hinges (-22, 2) and (22, 2).
- **Lamps, from it**: red (-44, 20), blue (-11, 19), green (12, 20), violet (43, 19). *The two in the middle are on its leaves and go with them*: gone from sight in `open`, `bites`, `askew` and `draws-back`, where they fold in. The two on the posts stay.
- **A scrap of hush** lies 5 cells before the front of its lamp: blue (-11, 33), red (-44, 35).
- `fallen`: the middle of its opening, 44 wide and 68 long, is 16 cells behind its point; its top is to the front. Lay that middle on Echo.
- Bolts in `open`: blue (-51, -20), green (-31, -22), red (40, -21).

## To integrate it

- It has: prowls, faces, dashes, lanes, gust, lights that are set, plates.
- It lacks: going through it; bolts seen from one side; bodies laid on a body (lamps).
- **Changed from the text**: *the lamps are not on a lintel*. A lintel lies over the way, seen from above, and 16, 20, 28 and 34 wide cannot stand 26 apart without touching. Two are on the leaves, two on the posts: the way is free as soon as it is open. So it is **128 wide with its scrolls** (118 without; 112 said the text), 31 deep shut, 48 with its lamps, 62 open with its bolts.
- *Blue and green bolts stand on end*, 16 by 18 and 18 by 22, a rib between them.
- **`open` and `draws-back` are in two halves**: meant. Between them there is nothing to hit, for a shot either.
- *Let the hoods spring open only when one is behind it*: until then draw `open` with the hoods, that is, `draws-back` turned: or simply let the bolts be seen, they are 40 cells behind and out of reach. I would let them be seen: it is a reason to go through.
- 128 wide, it needs 64 cells from a wall to turn: in a room of 276 by 216 its middle stays within 74 of the room's middle, right and left, and 44, up and down.
- **The page**: *"Ninety-six locks, and you never knocked"* is right if every level has one door; the rooms have many more. "Hundreds of locks" would be safer.
- Programs: `c97.py`, `t_door96.py`.
