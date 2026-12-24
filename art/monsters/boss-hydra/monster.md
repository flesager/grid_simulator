# The Hydra of Lerna

![The Hydra of Lerna](concept.png)

## Idea

Blue cuts a neck. Red must close the stump, or two heads grow.

## Inspiration

Greek myth: Apollodorus, *Library*, 2.5.2, the same page as Carcinos. The hydra of the marsh of Lerna has nine heads; for each one struck off, two grow; Iolaus burns the stumps with brands while Heracles cuts, and that is how it is beaten. This religion is no longer practiced in that form.

Mine: one cannon for each of the two men, blue for the blade and red for the fire; the beast as a heap of coils against the wall, so that there is no going behind it.

Well-known modern versions: many films and games show it as a dragon on four legs, or give its name to an organization. Ours is the old one: a water snake, no legs, no wings, and no emblem.

## Fight

- **Movement**: planted against the far wall. Its necks swing in front of it over 120 degrees.
- **Attack**: the head nearest to the player draws back for 0.9 s, then strikes a lane 24 cells wide and 130 long. From side to side, the next head waits ahead.
- **Weak points**: the necks, **blue**; the stumps, **red**, set forward on the body so that a long wave finds them. Heads, body and tail reflect.
- **Stages**: one for each stump closed. A neck that is cut leaves a stump that glows; after 6 s it splits into two thinner necks. Five at most. The last neck strikes twice in a row.
- **What the player must understand**: one color cuts, the other closes. Cutting all of them at once is how one loses.

## Level

Level 9. Two colors that answer each other: the first time that breaking a part is not enough.

## To integrate it

- **Already there**: a part that comes later or grows back (Ammout); a part under another.
- **Missing**: Arms (a piece hung on a joint, that turns); lanes from Ground.
- **What the drawing shows**: the fight when it is played badly: the stumps of both sides have already split, and the middle one glows. It opens with three necks (the user's choice), of 16 cells.
- **Changed from the catalogue**: once split, the necks are 13 cells wide, the least that blue can hit.
- **In the game**: the neck grows out of the tip of its stump, that shows from the start, dark; only the lower half of a neck is blue, the upper one is scales. The necks that come later are as thick as the first ones; all have the thin heads, or they would touch. They sway together, spread as a fan, for one to fly between two heads.
- **To be measured**: red on a stump at 60 to 100 cells must close it in about 3 s of held fire, half of the time given. Too slow, the fight cannot be won: the first thing to try.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, from the top left corner of the file. White is all that is not named.

![The body](shape.png) ![A neck](shape-neck.png) ![A thin neck](shape-neck-thin.png) ![A stump](shape-stump.png) ![A head](shape-head.png) ![A thin neck's head](shape-head-thin.png)

It is in pieces, each drawn at rest, root at the top, front downward:

| File | Size | Color | Its joints, in its own cells |
|---|---|---|---|
| `shape.txt`, the body | 117 by 44 | white | three sockets: (20, 40), (55, 40), (90, 40) |
| `shape-neck.txt`, half a neck | 16 by 50 | **blue** | (8, 4) and (8, 46) |
| `shape-neck-thin.txt`, half a thin one | 13 by 50 | **blue** | (6.5, 4) and (6.5, 46) |
| `shape-stump.txt` | 30 by 30 | **red** | (15, 0) |
| `shape-head.txt` | 36 by 33 | white | (18, 12) |
| `shape-head-thin.txt` | 28 by 27 | white | (14, 10) |

- **A neck** is two of the same half, end to end: the first joint of the first half on a socket, the first joint of the second on the last of the first, the head's joint on the last. The ends are round: they turn without a gap. From socket to head: 84 cells. From the wall to the tip of the nose, straight: 145.
- **Order**: necks, then the body over their roots, then stumps over the body, then heads over the necks.
- **At the start**: three thick necks, one on each socket.
- **A stump** takes the place of a neck, on the same socket: 26 of its 30 rows stick out in front of the body, open in front and on both sides. Two stumps side by side leave 5 cells between them.
- **Two thin necks** start 6 cells left and right of the socket.
- **Width**: at rest, with the outer necks no more than 8 degrees outward, all is within 120. Swinging, they go out of it.
- **Changed from the concept**: the body is wider and lower, its three sockets in line; the two horns of each head are shorter, its tongue is drawn only.
- The tail makes the body not quite symmetrical.
