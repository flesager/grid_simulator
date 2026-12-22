# The Great Ear

![The Great Ear](concept.png)

## Idea

An abandoned listening station that goes on spying. It sees nothing: it hears where each shot comes from, and answers at that place.

## Inspiration

Contemporary theme: surveillance, mass listening, the machine nobody switched off. No particular work: the shapes come from real things, the dishes of radio telescopes and the lattices of antennas. Its heart has the shape of the cochlea, the snail of the inner ear.

Mine: a machine that hears instead of seeing, the three sensors each at the focus of a dish.

Avoided on purpose: the single red eye and the voice of the cold computer, already taken by famous films and games. It has no eye, no face and no voice.

## Fight

- **Movement**: at the center of the room, it turns by quarter turns toward the last noise.
- **Attack**: one second after a shot by the player, it sends a wave to the place it was fired from. Shoot, then move. A shot that bounces fools it: it aims at the mirror.
- **Weak points**: three sensors, **red** (great dish), **blue** and **green** (small dishes); then the cochlea, **violet**.
- **The dishes**: they reflect the wave and gather it on their sensor. Firing into the hollow hurts more than aiming at the sensor from the side; from behind, the dish protects it.
- **Stages**:
  1. Three sensors: the ring is closed.
  2. Each broken sensor makes it deaf to that color and brings down a third of the ring.
  3. Ring open: the cochlea only feels violet. The player must fire red at one of the two exchangers of the room, at the right angle.
- **What the player must understand**: the player is the one guiding it; and violet has to be made.

## Level

Levels 7 and 8. The first boss fight with violet: the exchanger is in the room, fixed, and it is the only new thing to understand. At level 8: a single exchanger, and it answers twice.

## To integrate it

- **Already there**: mirrors of any shape, a red to violet exchanger (in a wall, with open ground in front), violet, reflected shots.
- **Missing**: a monster in several parts; turning by quarter turns; remembering where the last shot was fired; an enemy shot.
- **To be measured**: how much the dishes gather. The great dish is 114 cells wide, under two wavelengths of red (66): the gain will be modest. The small ones (44 cells) should work well for blue (15), and probably barely for green (36). None of this was tried in the game.
- The blue and green sensors are 13 cells wide, the minimum for a boss.
- **To be cut up**: the ring into three arcs, at the three dark joints. It touches `v` through a line of `o`: those cells must let the waves through.
- Shape: 114 by 102 cells. Symmetrical, except for the colors of the two small sensors and the spiral.
