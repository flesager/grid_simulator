# The Cicada

![The Cicada](concept.png)

The drawing, on the right, from left to right and top to bottom: moving, reloading, seen the other way round; firing left, right, both; hurt, nearly dead, dying. Bottom left: at the game's own size.

## Idea

A white cicada that sings with its sides: a blue membrane on the left, a red one on the right, under the wings. When it dies, it leaves its old skin.

## Inspiration

Greek myth: Plato tells (*Phaedrus*, 259) that cicadas were once humans so charmed by the song of the Muses that they forgot to eat, and died singing. Nature does the rest: the cicada sings with two membranes, one on each side of its body, and comes out of its old skin to grow.

Mine: the colors, the wings swept into an arrow, the bands on the belly that count the hull, and the shed skin as death. I know of no character that looks like it; insects seen from above are common in shooting games, hence the round look and the big eyes.

## How it shows

- **Moving**: the wings quiver.
- **Firing**: the wing on the firing side opens at once and uncovers its membrane; both for green.
- **Reloading**: the color leaves the wing and fills it again, from the shoulder to the tip.
- **Hurt**: five bands on the belly, one per hull point; they turn black one by one. At one point, it trembles.
- **Dying**: the back splits, a light escapes, and only the skin is left, empty and gray. At the checkpoint, a new cicada comes out of it. It is the most natural death for a game where one starts again.

## Outline

In cells, nose up, center at (0, 0), `y` downward, with a dark outline of 0.3:

- right wing: (1.2, -3) (3.9, -1.8) (5.5, 1.8) (6.1, 5.9) (4, 5.2) (2, 2); the left one mirrored
- right membrane, red: (1.9, -1.8) (3.5, -1) (4.7, 2) (5.1, 4.5) (3.8, 4) (2.5, 1.6); the left one, blue, mirrored
- body: (0, -3) (2, -2.6) (2.1, 1) (1.5, 4.4) (0, 6.6), and its mirror image
- head: (0, -6.1) (1.9, -5.8) (3.6, -4.5) (3.1, -2.7) (1.5, -1.9) (0, -1.7), and its mirror image
- eyes: dark discs at (±2.55, -4.15), radius 1
- bands: five strokes of 0.5, from y = 0.7 to 4.9

## To integrate it

- **Size**: 12 by 13 cells. Readable at 80%. It shows its direction best: its shape is an arrow, like today's ship.
- **Already there**: `loaded` for the membranes, the hull points, the aim.
- **Missing**: knowing whether a cannon is firing right now, for the wing; the skin left behind; the animation of coming out.
- It has no visible mouth: it is the proposal furthest from the first idea.
