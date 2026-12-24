# The Murmuration

![The Murmuration](concept.png)

## Idea

Sixteen birds fly as one shape. The shape tells the attack, and they break each other when they are close.

## Inspiration

An animal: starlings at dusk, that gather by thousands and turn together before they settle for the night.

Mine: reading a flock as one reads a face; the great bird that the small ones draw.

No known modern version is near it: these are starlings, speckled and with a pointed beak, none of them has a face or a name.

## Fight

- **Movement and attack**: three shapes, shown 0.9 s before they move, chosen for what the player has done for 2 s.
  - The **arrow**, a great bird: it dives across the room. This is the one drawn.
  - The **ring** round the player, 70 cells wide, that closes in 2.5 s, with a gap of 30 that turns slowly (small plan on the left).
  - The **wall** that sweeps the room, with a hole (small plan on the right).
  - Between two, a tight ball that turns in the middle for 3 s.
- **Weak points**: every bird: six **blue**, six **green**, four **red**, three of which fly side by side. One that breaks sends out its color, as enemies do, and wears its neighbors.
- **Stages**: 16, 10, then 5 birds: fewer, faster. The last three scatter and dive one by one.
- **What the player must understand**: fire when they draw together: one bird brings down three.

## Level

Level 17. All three colors at once, in a target that opens and closes.

## To integrate it

- **Already there**: small ships, the wave of what breaks, circles round the player.
- **Missing**: Swarm (up to 16 bodies that hold a formation and count as one boss).
- **Changed from the catalogue**: behind the sixteen, a pale smoke of hundreds of specks draws the outline of the shape. Sixteen birds of 13 cells alone do not read as one creature. The smoke is only drawn: no effect, no strength, and it thins out with the birds.
- **In the game**: the shapes come in turn, whatever the player does; with fewer than six birds, no wall. Their wings do not beat, and there is no smoke.
- **To be measured**: whether the chain goes off too well with red; the ticks with 16 bodies in flight.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, from the top left corner of the file. White is all that is not named.

![The flock](shape.png) ![A bird, wings open](shape-bird.png) ![A bird, wings half shut](shape-bird-dive.png)

- `shape-bird.txt`: **19 by 17** cells; `shape-bird-dive.txt`: **15 by 17**: the two beats of the wings. Each is exactly symmetrical, beak to the front, and turns around its middle: (9, 8) and (7, 8). All of it breaks, but for the beak (4 cells).
- Only blue is drawn: read `b` as `g` or `r`.
- `shape.txt`: **129 by 110** cells: the sixteen as an arrow, in sixteen pieces on purpose. It is a list of places more than a body. The middles, from the beak of the arrow to its tail:

| Color | Middles |
|---|---|
| blue | (64, 101), (26, 69), (102, 69), (64, 45), (44, 8), (84, 8) |
| green | (44, 82), (64, 82), (84, 82), (9, 55), (119, 55), (64, 27) |
| red | (44, 64), (64, 64), (84, 64), (64, 8) |

- **Changed from the concept**: the birds are a little larger (13 cells was too small for green), 19 to 20 apart. The tail of the arrow has three birds instead of two, so that all fit in 110 rows. The smoke behind them is not in the cells.
- **Red** asks for 28 cells: a red bird has 19. Its three in line make 59; the fourth, alone in the tail, is there for the chain. If red wears them too slowly, make it three reds and seven blues.
