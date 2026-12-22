# The Ghost Net

![The Ghost Net](concept.png)

## Idea

A fishing net lost at sea that goes on fishing by itself. To reach its bag, the player must go into its mouth.

## Inspiration

Contemporary theme: the pollution of the seas. Fishermen and scientists really call "ghost nets" the nets that were lost or abandoned, and that drift and still catch things years later. The shape is that of a trawl seen from above: two wings, floats, steel doors that hold the mouth open, a bag at the end.

Mine: the net as a beast, its catch that happens to draw a face (two tires, a fishbone), the mouth that is both the trap and the way in. I found no boss of this kind in a game; monsters made of waste exist, but not a net.

## Fight

- **Movement**: it drifts toward the player, mouth first, swaying. Slow, it never moves back.
- **Shots**: it spits out what it has swallowed. **Blue buoys** (8 cells), slow, that sway; **green bottles** (6 by 11), straight and faster. Each breaks to its color.
- **Trap**: inside the mouth, the ship is slowed down. If the wings have time to close (three seconds), one hull point.
- **Weak points**: six **blue** floats; two wings of mesh covered in seaweed, **green**; the bag, **red**, sheltered from everywhere except through the mouth.
- **Stages**:
  1. Everything floats: the mouth opens, and closes on what comes in.
  2. Three floats broken on one side: that wing sinks, no longer closes, and the player can enter from that side safely.
  3. A green wing broken: it spins and fires in every direction, but the bag shows from farther away.
- **Shortcut**: a confident player can go in from the start and fire red into the bag, breaking nothing else.
- **What the player must understand**: the danger is also the way in; it can be reduced first, or faced at once.

## Level

Levels 3 and 4. The three colors, each on a clearly separate part, and a real choice: caution or speed. At level 4: the wings close faster, and white hooks, which do not break, join the shots.

## To integrate it

- **Already there**: shapes with holes, colors, blue and green bodies that move.
- **Missing**: shots from a boss; a monster in several parts; an area that slows the ship; two or three positions of the wings (open, closed).
- **To be measured**: the mesh. Its holes are 4 to 5 cells, smaller than the shortest wave: it should stop nearly everything, like a solid wall. If so, the holes can be filled in the simulation and kept in the drawing.
- The mouth is 74 cells wide at the entrance but 34 at the back, in front of the bag: that is the limit for red (a wave of 66). To be tried; if it passes badly, spread the wings at the back.
- Floats of 13 cells, the minimum for a boss.
- Shape: 126 by 108 cells, symmetrical.
