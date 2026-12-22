# Echo

![Echo](concept.png)

The drawing, on the right, from left to right and top to bottom: moving, reloading, seen the other way round; firing left, right, both; hurt, nearly dead, dying. Bottom left: at the game's own size.

## Idea

A small creature with two heads on a single tail: a voice and its echo. The small mouth whistles, the big one rumbles; together they sing in tune.

## Inspiration

Greek myth: Echo, the nymph who had no body left, only a voice, and who repeated the ends of sentences (Ovid, *Metamorphoses*, book III). Here the voice has made itself a new body, large enough for itself and its echo.

Mine: the whole drawing. A white tadpole's body, two unequal heads, a tail of beads.

Worth knowing: there is a recent puzzle game in which one plays a dog with two heads, one red and one blue, at each end of a long body. The colors here come from our cannons, and the rest is different (heads side by side, seen from above, a white body, a tail, not a dog), but the idea "two heads, red and blue" is shared.

## How it shows

- **Moving**: the tail sways behind, a little late.
- **Firing left**: the small head opens its mouth and closes its eyes; the other one watches.
- **Firing right**: the big head does the same.
- **Firing both**: both heads sing, eyes closed.
- **Reloading**: the color leaves the muzzle and rises in it again, like breath coming back.
- **Hurt**: the tail has five beads, one per hull point. At each hit, the last one comes off. At one point, it trembles.
- **Dying**: the body fades; only the two mouths and their rings are left in the dark, then silence. At the checkpoint, the voice comes back and the body draws itself again around it.

## Outline

In cells, nose up, center at (0, 0), `y` downward. To be drawn in this order, with a dark outline of 0.3:

- tail, five discs (x, y, radius): (0, 3.7, 1.6) (0, 4.9, 1.3) (0, 5.9, 1.05) (0, 6.6, 0.8) (0, 7.2, 0.6)
- right fin: (1.6, 0.6) (4.2, 1.5) (5, 3) (3.2, 2.9) (1.5, 2.8); the left one mirrored
- body: (0, -0.5) (1.6, -1.6) (3, -0.6) (2.5, 1.2) (1.7, 3.2) (0, 3.9), and its mirror image
- left head: (-4.1, -4.1) (-2.9, -4.5) (-1.9, -3.7) (-1, -2.5) (-0.9, -0.9) (-2.1, 0.3) (-3.8, 0.4) (-4.9, -0.7) (-5.2, -2.2) (-5.1, -3.5)
- right head: (4.1, -5.3) (5.4, -4.6) (5.7, -2.9) (5.4, -1.1) (4.1, 0.4) (2, 0.4) (0.4, -1) (0.4, -2.9) (1.4, -4.5) (2.6, -5.6)
- muzzles: the front third of each head, blue and red; mouths: dark ovals at the end

## To integrate it

- **Size**: 11 by 13 cells. Readable at 80% too (9 by 10.5). The body that touches the walls stays today's (radius 3); in passages of 12 cells, 80% is safer.
- **Already there**: how far each cannon has reloaded (`loaded`), the aim, the hull points.
- **Missing**: knowing whether a cannon is firing right now; the tail that follows late; the death animation.
- The mouths are 3.5 cells off the axis, the cannons 2.25: bring the heads closer or move the cannons out a little.
