# The Tree Frog

![The Tree Frog](concept.png)

The drawing, on the right, from left to right and top to bottom: moving, reloading, seen the other way round; firing left, right, both; hurt, nearly dead, dying. Bottom left: at the game's own size.

## Idea

A small white frog with a voice sac on each cheek: the small one, blue, sings high; the big one, red, sings low.

## Inspiration

Nature: in green frogs, the male really has two vocal sacs, one at each corner of the mouth, which he inflates to sing. An animal that lives by its waves, and that one sees from above.

Mine: the two unequal, colored sacs, the white, the five spots on the back that count the hull.

Worth knowing: a very old, well-known game has a green frog, seen from above, cross a road. Only the animal and the view are shared. No myth here, but it goes well with monsters that come from the water.

## How it shows

- **Moving**: the hind legs stretch out; it swims more than it jumps.
- **Firing**: the sac on the firing side empties at once, with the wave; both sides for green.
- **Reloading**: the sac swells again and takes back its color. It is the most readable cannon of the three proposals: when full, it is ready.
- **Hurt**: five gray spots on its back, one per hull point. At each hit, a spot turns black. At one point, it closes its eyes and trembles.
- **Dying**: both sacs burst, it sinks; three bubbles and a ring in the water. At the checkpoint, it comes back to the surface.

## Outline

In cells, nose up, center at (0, 0), `y` downward, with a dark outline of 0.3:

- hind legs, strokes of 1.15: (1.6, 2.6) (4.7, 1.7) (2.9, 4.1) (4.7, 6.1), and the mirror image; front legs, strokes of 0.95: (2.2, -0.7) (4.1, 0.1) (4.9, -1)
- left sac, blue: disc at (-4, -2.6), radius 1.75; right sac, red: disc at (4.4, -2.6), radius 2.35 (42% of the radius when empty)
- body: (0, -5.7) (1.9, -5.2) (3.3, -3.2) (3, -1) (2.5, 1) (2.3, 3) (1.1, 4.2) (0, 4.4), and its mirror image
- eyes: white discs at (±1.75, -3.9), radius 1.2; pupils, radius 0.7
- spots, radius 0.4: (0, -1.5) (±1.15, -0.1) (±0.75, 1.7)

## To integrate it

- **Size**: 12 by 13 cells with its legs, 7 by 10 without them. Readable at 80%.
- **Already there**: `loaded` gives the size of the sac directly; everything is discs, polygons and strokes.
- **Missing**: legs that stretch with speed; the death animation.
- The wave leaves from the cheeks here: start the shot at the front of the sac, or leave the cannons where they are, the gap will hardly show.
