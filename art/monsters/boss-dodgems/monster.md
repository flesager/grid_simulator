# The Dodgems

![The Dodgems](concept.png)

## Idea

Be far off: they all run at the late one, and into each other.

## Inspiration

The ride. Checked: Max and Harold Stoehrer of Methuen, Massachusetts, filed on December 7, 1920, granted on March 29, 1921 ([US 1,373,108](https://patents.google.com/patent/US1373108)): a floor of iron plates, a live ceiling, a contact that rubs along it; and wheels that throw the car *in an unexpected direction*, on purpose. So "1920s" stands. **Ours**: nobody in them, a wheel that turns by itself, four noses (an arrow, a round one, a square one with a horn, one with two lobes). They are no maker's cars, and carry no name, number or star.

## Fight

As in `target/design/bosses9.md`. In short:

- **Weak points**: the motor of each, **blue**, **green**, **red**, **green**.
- **The motor is behind, not in front**: whoever has run into a wall, or into three others, has his nose against it. The lid flies forward over the seat, the rubber parts behind and swings aside: *bare from straight behind, and from nowhere else*. One sees at once where to go.
- The lamps are dark rings; lit, white discs. They tell whom it will run at: so does the nose.

## Letters and colors

- `b`, `g`, `r` the motor, or its marks on the lid; `#` edge of the rubber, coachwork, lamps, horn; `o` rubber, livery, seat, lines.
- **Without color**, as in chapters five and six: blue, thin lines; green, three bars; red, two wide bars. Shut things say it too, on a small dark plate 8 high: four thin lines, three bars, two wide ones.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side; sides not named are under 10 %. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 60.

![Blue](shape.png) ![Lit](shape-lit.png) ![Open](shape-open.png) ![Green](shape-green.png) ![Open](shape-green-open.png) ![Red](shape-red.png) ![Open](shape-red-open.png) ![The fourth](shape-fourth.png) ![Open](shape-fourth-open.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 46 by 53 | (23, 28) | the blue one, an arrow for a nose; shut, 0 % |
| `shape-lit` | 46 by 53 | (23, 28) | lamps lit |
| `shape-open` | 46 by 53 | (23, 28) | lid open. `b` (14, 7, 32, 25), 18 by 18: behind 100 %, else 0 |
| `shape-green` | 46 by 53 | (23, 28) | round nose, one band |
| `shape-green-lit` | 46 by 53 | (23, 28) | lamps lit |
| `shape-green-open` | 46 by 53 | (23, 28) | `g` (12, 6, 34, 26), 22 by 20: behind 100 %, else 0 |
| `shape-red` | 46 by 53 | (23, 28) | square nose, three bars, a horn at its side |
| `shape-red-lit` | 46 by 53 | (23, 28) | lamps lit |
| `shape-red-open` | 46 by 53 | (23, 28) | `r` (10, 5, 36, 27), 26 by 22: behind 100 %, else 0 |
| `shape-fourth` | 46 by 53 | (23, 28) | green too: two lobes, a chequer |
| `shape-fourth-lit` | 46 by 53 | (23, 28) | lamps lit |
| `shape-fourth-open` | 46 by 53 | (23, 28) | `g` (12, 6, 34, 26): behind 100 %, else 0 |

## Joints and centers

- Four bodies, each turned round its point, the middle of the car. The nose is 20 to 25 in front of it, the rubber 23 behind; open, the two flaps 27 behind.
- **A crash at one place**: four cars come to rest with their points **38** from it, 90 degrees apart, and do not overlap (counted on the cells: 1 cell at 36, 40 at 31).
- Against a wall: the point 25 from it.
- The pole stands on the point 5 cells behind (open: 3 in front): the sparks of the wire start there.

## To integrate it

- *Lamps*: none drawn on the body. A light that a body gives is white (`#`), never the yellow of a target.
- *Nothing is hollow* but the late one: the gaps in a body (`.`) are places where waves go in, not outlines.
- It has: settle and run, several bodies, stunned by walls.
- It lacks: whom it goes for, crashes between bodies. The two beams of light on the floor (white, 40 long) are drawn by the game.
- **Changed**: *from under the bonnet to under a lid at the back* (see above). 32 by 47 for the car, in place of 30 by 40: a red motor of 26 and its rubber need it. The file is 46 by 53, for the flaps. The lane of a run stays 32 to 34.
- To be fired at from behind, the crash must leave the outside free: at 60 cells from a wall at least, or one cannot get behind the car that came from there.
