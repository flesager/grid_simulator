# Nian

![Nian](concept.png)

## Idea

Red does not hurt it: it drives it off, its back turned.

## Inspiration

China: the beast of the New Year, that comes out on the last night of the year and is driven away with red, light and noise. The tale explains the feast's customs. The customs are old; the beast itself is only found in writing from the early 20th century, and its descriptions differ: a lion's face, a dog's or a bull's body, one horn or two, great teeth. It is a tale that is told, not a figure that is worshipped; the feast is very much alive, and the fight does just what it does: nobody kills the beast, it is chased away.

Mine: this mix, a lion's head with one horn on a bull's shoulders; the coat in curled tufts; the tail like a flame.

Well-known modern versions: several online games have a Nian for their New Year events, often horned, golden and red. Ours is white, blue and green, with no gold, no saddle and no fireworks on it. It is not a lion dance costume either: no pompons, no mirror, no eyelashes, no fringe.

## Fight

- **Movement**: it prowls at 60 to 90 cells, crouches (0.9 s), and leaps on the player, or to where they are going one time in two.
- **Red**: a red wave it feels makes it bolt to the far side, its back open, for 1.8 s. Three times within 10 s and it gets used to it: it shakes its head, and the next one does nothing.
- **Weak points**: the tail, **blue**; then the back, **green**. Head, mane and legs reflect.
- **Stages**:
  1. The tail, then the back.
  2. Under half its strength, two leaps in a row; red still works, but only as it crouches.
- **What the player must understand**: red frightens it: use it to see its back.
- **At the end**: it flees out of the room (the user's choice). It does not fall in pieces like the others.

## Level

Level 13. A color that is not for breaking: the first use of red as a tool.

## To integrate it

- **Already there**: Ammout's walk and charge; a landing as a strike.
- **Missing**: Senses (which color a boss feels, and how strongly).
- **Changed from the catalogue**: no red at all drawn on the head and mane. In this game red means "breaks to red", and here it would be a lie. The body is wider, for the forelegs to be seen on each side of the mane.
- With the color-blind palette the back is grey next to white: its curls and its thick outline tell it apart; make it pulse when it is open.
- **To be measured**: that red, wide as it is, does not make it bolt by accident all the time.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, from the top left corner of the file. White is all that is not named.

![In the game's cells](shape.png)

- `shape.txt`: **80 by 110** cells, head to the front. Exactly symmetrical but for the tail (rows 0 to 27).
- Tail, **blue**: (27, 0, 53, 23), 26 by 23. Open from behind and from both sides.
- Back, **green**: (17, 23, 63, 71), 46 by 48. Open from behind along all its width once the tail is gone (43 % before), and on the first 16 rows of its sides.
- White: the head (16, 55, 64, 109), the mane (12, 65, 68, 110), the hind legs (2, 39, 17, 62) and (63, 39, 78, 62), the forelegs (0, 62, 17, 107) and (63, 62, 80, 107).
- **It turns** as a whole, around the cell (40, 55).
- **Changed from the concept**: in the drawing its hind legs and tail closed the back in from all sides: nothing could have reached it. The rump now rises 9 cells behind the hind legs, which are lower and further out, and the tail is shorter.
- One body, one pose. For the leap, the same shape over its shadow.
