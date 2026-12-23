# The Moth

![The Moth](concept.png)

## Idea

It flies to the last waves it felt. One's shots call it: onto a lamp, or onto oneself.

## Inspiration

Moths and lamps, nothing else. Its anatomy is a real one's: four wings, the fore pair over the hind pair; feathered antennae; a thorax of fur; a rolled tongue.

Mine: the marks on its wings are rings of waves, not eyes: it is with them that it feels the shots.

Well-known modern versions: a giant moth of Japanese films, all in orange and yellow with eyes on its wings, and a moth man of American tales. Ours has neither their colors nor their eyes, and nothing human.

## Fight

- **Movement**: three lamps stand in the room. It flutters at 0.6 toward the place it last felt a strong wave, which is mostly where a shot lands. After 3 s without a wave it comes to the player.
- **Attack**: it sheds dust: pale patches 30 cells across, that burn who stays in them after 0.9 s, and are gone after 5 s.
- **The lamps**: fire at a lamp, of its color: it lights for 6 s, and the moth settles on it for 4, wings flat. Each can be lit twice.
- **Weak points**: the wings, **green**; the body, **blue**.
- **Stages**:
  1. Two pairs of wings, twice as weak when it is settled.
  2. No wings: it crawls, quicker to turn. Its body is bare only on a lamp.
- **What the player must understand**: it comes to your shots: choose where they land.

## Level

Level 7. The first boss that one leads, rather than chases.

## To integrate it

- **Already there**: lamps are triggers that go off again; swaying flight as the net's.
- **Missing**: Senses (where the strongest wave was felt in the last second); Traces (ground that burns).
- **Changed from the catalogue**: the dust is ivory, with a dashed edge, not yellow: in the color-blind palette yellow is the color of violet waves. The abdomen sticks out behind the wings, so that blue can be reached from there.
- Each lamp has its color; the lit one shines. In a color-blind palette, the lit one should also pulse.
- On each side, the two wings fall together, as one part.
- **To be measured**: that 8 bots of 10 bring it to a lamp within 6 s.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, from the top left corner of the file. White is all that is not named.

![Wings flat](shape.png) ![Wings raised](shape-shut.png)

- `shape.txt`: **114 by 82** cells, exactly symmetrical, wings flat, as when it is settled. `shape-shut.txt`: **70 by 82**, wings raised: the other beat. Their middles are the same: put column 35 of the second on column 57 of the first.
- Wings, **green**: (0, 6, 50, 60) and (64, 6, 114, 60), 50 by 54 each. Open from their outer side and from behind. Raised: (1, 6, 30, 60) and (40, 6, 69, 60), 29 by 54.
- Abdomen, **blue**: (49, 0, 65, 31), 16 by 31. Open from behind; from the sides once the wings are gone.
- White: fur (44, 30, 70, 57), head (47, 52, 67, 70), antennae (22, 60, 92, 82).
- **Joints** of the wings, if they are to be moved otherwise: (52, 40) and (62, 40).
- When it crawls, only the wings are taken away.
- **Changed from the concept**: straight, not tilted. The antennae are solid feathers, their barbs being too thin for the grid; no forelegs, no rolled tongue.
