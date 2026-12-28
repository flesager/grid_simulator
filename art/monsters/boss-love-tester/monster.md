# The Love Tester

![The Love Tester](concept.png)

## Idea

One hand hot, one hand cold, at once.

## Inspiration

The machines of the penny arcades. Checked: J. Frank Meyer's Exhibit Supply, Chicago, sold *Love Testers* from about 1930 (a patent of that year; [Atlas Obscura](https://www.atlasobscura.com/articles/history-of-love-tester), read in extracts only). **To correct in `bosses9.md`**: *the Love Testers we found described have one grip, for one person*. Two people, one on each side, held the electrodes of its sister, the *Cupidoscope*: our machine is nearer to that one, so say "some of them". How common each kind was, we did not find. Two people with one contact each, their free hands joined, is a home toy by a Japanese maker (1969, from memory): *ours has nothing of its look*. **Ours**: two hands of brass with a palm to touch, the boards that part them, a heart behind glass, bells, the sulk. Not a word on it: a flake, a flame, a ring crossed out.

## Fight

As in `target/design/bosses9.md`. In short:

- **Weak points**: the heart, **green**. The palms are not wounded: *a flame*, **red**, and *a flake*, **blue**, are the two half masks.
- The needle says all: hanging, at rest; half up, one palm; upright, both; left, cold; right, hot; hanging under a crossed-out ring, hopeless.
- *Swoons* and *peeps*: the heart whole, bare. *Crack*: a strip 20 wide.
- Sulking or peeping, its arms are in the drawing of the machine.

## Letters and colors

- `r` the flame, `b` the flake, `g` the heart, the kiss; `#` brass, dial, glass, edges; `o` wood, needle, signs, lines.
- **Without color**, as in chapters five and six: blue, thin lines; green, three bars; red, two wide bars. Shut things say it too, on a small dark plate 8 high: four thin lines, three bars, two wide ones.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side; sides not named are under 10 %. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 60.

![At rest](shape.png) ![Half](shape-half.png) ![Cold](shape-cold.png) ![Hot](shape-hot.png) ![Hopeless](shape-hopeless.png) ![A crack](shape-crack.png) ![Swoons](shape-swoons.png) ![Sulks](shape-sulks.png) ![Peeps](shape-peeps.png) ![Flame](shape-hand-flame.png) ![Flake](shape-hand-flake-right.png) ![Shut](shape-hand-shut.png) ![Slaps](shape-hand-slaps.png) ![Screen](shape-board.png) ![Kiss](shape-kiss.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 162 by 66 | (81, 33) | at rest; `g` only a bit behind the glass, 0 % |
| `shape-half` | 162 by 66 | (81, 33) | one palm: half up |
| `shape-cold` | 162 by 66 | (81, 33) | verdict: cold |
| `shape-hot` | 162 by 66 | (81, 33) | verdict: hot |
| `shape-hopeless` | 162 by 66 | (81, 33) | verdict: hopeless |
| `shape-crack` | 162 by 66 | (81, 33) | the glass ajar. `g` (71, 34, 91, 59), 20 by 25: front 90 %, else 0 |
| `shape-swoons` | 162 by 66 | (81, 33) | glass open, bells ringing. `g` (68, 34, 94, 59), 26 by 25: front 100 %, else 0 |
| `shape-sulks` | 162 by 66 | (81, 33) | arms crossed, nothing to hit; *hide the two hands* |
| `shape-peeps` | 162 by 66 | (81, 33) | between its fingers. `g` (68, 34, 94, 59): front 100 %; *hide the two hands* |
| `shape-hand-flame` | 46 by 64 | (23, 26) | left hand, held up. `r` (9, 13, 38, 38), 29 by 25: front 83 %, else 4 or less |
| `shape-hand-flake` | 46 by 64 | (23, 26) | left hand. `b` (13, 20, 33, 36), 20 by 16: front 80 %, left 31 %, right 19 % |
| `shape-hand-shut` | 46 by 64 | (23, 26) | left hand, a fist |
| `shape-hand-slaps` | 46 by 64 | (23, 26) | left hand, down on the floor, fingers in front |
| `shape-hand-flame-right` | 46 by 64 | (23, 26) | right hand. `r` (9, 13, 38, 38): front 83 % |
| `shape-hand-flake-right` | 46 by 64 | (23, 26) | right hand. `b` (14, 20, 33, 36): front 79 %, left 19 %, right 31 % |
| `shape-hand-shut-right` | 46 by 64 | (23, 26) | right hand, a fist |
| `shape-hand-slaps-right` | 46 by 64 | (23, 26) | right hand, down |
| `shape-board` | 8 by 54 | (4, 27) | a screen on the floor, planted: one in front of each board of the machine |
| `shape-kiss` | 26 by 20 | (13, 10) | a kiss, a body of its own. `g` (0, 0, 26, 20): 100 % from all sides |

## Joints and centers

- **Bodies**: the machine, its point in its middle; the two hands, their points **66 to the left and to the right of it, 12 in front**. The palms are then 132 apart, level with the front of the machine.
- *The hand is hinged at its heel*, 10 in front of its point: held up, its fingers lie on the wall, its palm to you; slapped down, they reach 37 in front of the point. The middle of the half circle is 20 in front of the point.
- *The boards.* Those of the machine, 45 to each side of its middle, end 27 in front. **That is too short** (worked out): from the middle of the room, farther than 40, both palms would lie open. So **`shape-board`**, a screen of 8 by 54 on the floor, carries each of them on: its point 45 to the side and 53 in front of the point of the machine, its end 80 in front. From the middle of the far side one then sees the outer 7 cells or so of each palm, no more; and one goes round both ends in some 140 cells. *To be tried in the room.*

## To integrate it

- *Lamps*: none drawn on the body. A light that a body gives is white (`#`), never the yellow of a target.
- *Nothing is hollow* but the late one: the gaps in a body (`.`) are places where waves go in, not outlines.
- It has: planted, fans, lanes, stalks (the kiss).
- **Added**: the two screens, see above. They stand all through the fight; between them, 82 cells lie open before the heart.
- It lacks: the needle, a pose here. A palm that is on: brighten it, and shake the hand by one cell.
- 162 by 66 in place of 160 by 54: bells on top, hands that peep in front; the machine alone is 160 by 56. Over 130, meant.
- Stage 2, flame and flake swap: all four hands are drawn. The `-right` ones are the mirrored `left` ones to a cell or two; `MIRRORED` poses would do.
- The kiss is 26 by 20: three bars, so nobody takes it for a red one.
