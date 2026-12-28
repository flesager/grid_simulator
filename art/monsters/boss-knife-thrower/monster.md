# The Knife Thrower

![The Knife Thrower](concept.png)

## Idea

Stand still.

## Inspiration

The circus of the 19th century: a thrower outlines with his knives whoever stands before the board. Checked: such acts are known in Europe and America in that century, and one name for them, *impalement*, is found from 1871; nobody knows who began. The *turning* wheel is much later (America, 1938): **his board never turns**. The man himself is a jointed figure of turned wood, with a painted moustache and parting: no costume of a people, no hat, no feather, nobody's portrait. **Ours**: the board on his back like the shell of a tortoise; on it, between the scars, the pale place where his partner stood.

## Fight

As in `target/design/bosses9.md`. In short:

- **Weak points**, on his back: **blue**, **green**, then the belt of knives, **red**.
- *Upright, the board covers all of it.* Bent, it stands up before him on its edge: bare from behind only.
- He bends over the knives that stand round where one was: who has not moved is right before his face, and has to go round him.
- The hands say what comes: a fan, one, three.

## Letters and colors

- `b`, `g`, `r` his back; `#` painted wood, edges, knives, the pale figure; `o` the board, cloth, hair, scars.
- **Without color**, as in the last chapter: blue, thin lines; green, three bars; red, two wide bars. **Shut**, what is to come is told by small studs in a pale plate, out of reach: one for blue, three for green, two for red. None here: upright, nothing of his back shows.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 60.

![He walks](shape.png) ![Seven knives](shape-fan.png) ![One knife](shape-one.png) ![Three](shape-three.png) ![Bent, blue](shape-bent.png) ![Spares](shape-spare-green.png) ![The belt](shape-bent-red.png) ![In the floor](shape-knife-stands.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 70 by 82 | (33, 37) | he walks, his board on his back |
| `shape-fan` | 70 by 82 | (33, 37) | seven knives as a fan: the outline comes |
| `shape-one` | 70 by 82 | (33, 37) | one knife, one eye closed: the apple comes |
| `shape-three` | 70 by 82 | (33, 37) | three knives between his fingers: three lanes come |
| `shape-bent` | 70 by 82 | (33, 37) | bent double, a knife out of the floor. `b` (23, 16, 43, 33), 20 by 17: behind 90 %, aslant behind 57 % or more, sides 10 % at most, front 0 |
| `shape-spare` | 70 by 82 | (33, 37) | he takes his spares out of his boot: the same part, as open |
| `shape-bent-green` | 70 by 82 | (33, 37) | bent double, a knife out of the floor. `g` (21, 14, 45, 36), 24 by 22: behind 92 %, aslant behind 57 % or more, sides 10 % at most, front 0 |
| `shape-spare-green` | 70 by 82 | (33, 37) | he takes his spares out of his boot: the same part, as open |
| `shape-bent-red` | 70 by 82 | (33, 37) | bent double, a knife out of the floor. `r` (19, 14, 47, 35), 28 by 21: behind 100 %, aslant behind 57 % or more, sides 10 % at most, front 0 |
| `shape-spare-red` | 70 by 82 | (33, 37) | he takes his spares out of his boot: the same part, as open |
| `shape-knife` | 6 by 15 | (3, 8) | a knife that flies |
| `shape-knife-stands` | 6 by 14 | (3, 8) | a knife in the floor, seen from above; no body: it stops nobody |

## Joints and centers

- One body; its point is between his shoulders. The board, upright, is 57 across, its middle 8 cells behind the point.
- **The knife he pulls** is 7 cells left of the point and 35 in front: bring that place over the knife that stands. The ring of seven has a radius of 14 round where one stood.

## To integrate it

- It has: stalk, strikes, lanes.
- It lacks: knives that stay, and are fetched one by one.
- 70 by 82 with arms, knives and board; walking, 58 by 71 (50 by 46 said the text, without the board).
- *Between two knives he does not stand up again*: hold `shape-bent`, and slide him from one to the next.
- The knives of the ring are cream and steel, 6 by 14: dots on the floor before, `shape-knife` in the air, `shape-knife-stands` after.
