# The Weathercock

![The Weathercock](concept.png)

## Idea

Its arrow points where the squall will come through; at that moment its tail is still, and open.

## Inspiration

An object: the cocks of sheet metal on roofs and steeples, that turn to face the wind. A cousin in the public domain: the golden cockerel of Pushkin's tale (1834), which turns on its spire toward the danger that is coming.

Mine: a cock that calls the wind instead of obeying it; the compass rose under it as the floor of the room; the feathers as shots.

No known modern version is near it. It is a cut-out sheet, riveted, seen from its side, not a cartoon rooster standing up.

## Fight

- **Movement**: planted in the middle, it turns after the player at 0.009 radians a tick (4 s a turn).
- **Attack**: it stops, creaks for 1 s, and a squall goes down the lane the arrow points at, 44 cells wide, wall to wall. It pushes for 1 s, and what it carries strikes at its first instant. The cock stays still for 2 s more. Every other squall, it stops ahead of where the player is going.
- **Shots**: the tail drops a feather, **blue** and slow, every 0.8 s on whoever follows it.
- **Weak points**: the tail fan, **green**; then the comb, **blue**. The arrow, the head and the body reflect.
- **Stages**:
  1. Arrow and tail. The comb is sheltered.
  2. The tail broken, the comb is bare, and two squalls cross at right angles.
- **What the player must understand**: off the arrow, round to the tail.

## Level

Level 3. Two colors, one after the other, and a first lesson of place: go behind. Green asks for both buttons, as the back of Carcinos did a level before.

## To integrate it

- **Already there**: turning drawings (`turned_by`), wind (the Eagle's), strikes in circles, feathers.
- **Missing**: Ground, a strike shaped as a lane.
- **Changed from the catalogue**: 110 by 82 cells instead of 118 by 40. A cock flattened to 40 cells is no longer a cock: its silhouette is its comb and its tail, and both must rise above the arrow. The comb is on the head, not over the hub.
- **Where it turns**: around the middle of its body (the center of the rose), not around the round hub of the arrow, or the tail would sweep too wide.
- **To be measured**: that going from the lane to the tail (half a turn at 70 cells: 220 cells, 1.4 s) leaves a second of fire. The comb, once bare, is at the front: check that it can be hit from beside the arrow.
- With the color-blind palette green is grey: the tail stands out by its long feathers, not by its hue.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, from the top left corner of the file. White is all that is not named.

![In the game's cells](shape.png)

- `shape.txt`: **77 by 107** cells, the arrow pointing to the front. Not symmetrical.
- Tail fan, **green**: (10, 0, 56, 39), 46 by 39. Open from behind along all its width, and from its left side (92 %).
- Comb, **blue**: (0, 63, 21, 89), 21 by 26. Open from its left side along all its height, and from the front (81 %).
- White: the arrow's bar (62, 19, 67, 86) and head (52, 84, 77, 107), the body (31, 30, 54, 72), the head (15, 62, 35, 93), the legs between body and bar.
- **It turns** as a whole, around the cell (43, 53), the middle of its body. All of it stays within 58 cells of that point.
- **The lane** of the squall is centered on the arrow's bar, column 64, not on the pivot: 21 cells to the side of it.
- **Changed from the concept**: only 3 % smaller, to fit in 110.
