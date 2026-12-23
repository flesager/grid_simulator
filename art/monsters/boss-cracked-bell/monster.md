# The Cracked Bell

![The Cracked Bell](concept.png)

## Idea

A great bell swings along its beam. Its lip is blue, its shoulder red: one band for each cannon.

## Inspiration

A theme, not a story: real bells do crack when they are struck too hard on their own note, which is this game in one object. Founders already speak of a bell as of a body: crown, shoulder, waist, lip, mouth and tongue (the clapper).

Mine: the two bands; the crack that runs from one to the other; the eyes cast in relief on the waist, over a mouth and a tongue that are the bell's own.

No well-known bell is meant, and no real one is copied.

## Fight

- **Movement**: it swings along the long side of the room, as a pendulum: slow at both ends, 0.4 cells a tick at the middle, 6 s there and back. It shoves whoever is in its way, without wounding.
- **Shots**: at each end it tolls: a ring of ten small **blue** bodies that hang for 0.5 s, then fly at 0.5, one of them straight at the player.
- **Weak points**: the lip, **blue**, from the front and the sides; the shoulder, **red**, from behind and the sides. Both show from the start. The waist, the crown and the tongue reflect.
- **Stages**:
  1. Both bands whole; either can be first.
  2. One broken, the crack shows, and it swings a quarter faster.
  3. The second band broken, it splits in two and falls.
- **What the player must understand**: one band, one button. Holding both buttons is not better: on red it ruins the shot.

## Level

Level 1. One idea, two colors, nothing hidden: where to stand, and which button to hold.

## To integrate it

- **Already there**: the ring of shots (Humbaba's roar); parts that move and push the player.
- **Missing**: Arms in its simplest form, a body on a set swing.
- **To be cut up**: the crack is a drawn line. At stage 1 it should be hidden, or a mere scratch: the drawing shows stage 2 with both bands still on.
- The beam, the dotted ring and the two pale outlines of the swing are drawn on the ground only.
- **To be measured**: that a player who only holds the left button does not win; that a ring of ten is dodged by 9 beginners' bots of 10 (reaction 0.6 s).
- **Changed from the catalogue**: a face, and a tongue under the lip. The red band is a little narrower and higher (55 by 35 instead of 60 by 28): wider, the bell looked like a head in a woollen hat.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, from the top left corner of the file. White is all that is not named.

![In the game's cells](shape.png)

- `shape.txt`: **82 by 107** cells, exactly symmetrical. `shape-cracked.txt`: the same, cell for cell, with the drawn lines of the crack.
- Shoulder, **red**: (13, 12, 69, 47), 56 by 35. Open from both sides, and from behind on each side of the crown (57 % of its width).
- Lip, **blue**: (0, 71, 82, 98), 82 by 27, of which at least 15 thick. Open from both sides, and from the front on each side of the tongue (80 %).
- Crown (29, 0, 53, 12), waist (9, 43, 73, 78), tongue (33, 98, 49, 107): white.
- One body, nothing turns. It swings by moving as a whole.
- **Changed from the concept**: the crown is narrower and the tongue shorter, to leave more of both bands open; the bell is never tilted.
