# Charybdis

![Charybdis](concept.png)

## Idea

It swallows the sea, then gives it back. Its throat only opens while it pulls.

## Inspiration

Greek myth: *Odyssey*, book 12: across from Scylla, three times a day she sucks down the black water, and three times she gives it back; no one could save who is there when she swallows. Homer says nothing of what she looks like. This religion is no longer practiced in that form. Ours: three crests of foam that wind round a throat; knots of green water at their tips; reefs round the throat. In many games and films she is a mouth full of teeth at the bottom of a hole: ours has reefs and no teeth, and it is the water itself that is the beast.

## Fight

- **Movement**: none: it turns on itself, in the middle.
- **Attack**: 4 s it pulls everything in, faster with the water than against it; then it throws back what it took, planks and boats, on paths that curve.
- **Weak points**: the eddies at the tips of the three crests, **green**; the throat, **red**, while it pulls.
- **Stages**: each eddy broken, its crest falls, and there is one way more to the throat. None left, the throat is bare, and pulls twice as hard.
- **What the player must understand**: go round with the water, never against it.

## To integrate it

- **It turns** a little at each tick: as Bakunawa does.
- The wrecks are its shots.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them.

![In the game's cells](shape.png)

`shape.txt`: **103 by 109** cells, not symmetrical: it winds. In pieces, on purpose: three crests, nine reefs, water between them. Cut by the game's own `drawing.rs`, in a private copy: it loads, facing the four ways and turned.

| Piece | Letter | Within | Role | Falls with |
|---|---|---|---|---|
| low eddy | `g` | (40, 80, 70, 109) | limb | |
| left eddy | `g` | (0, 15, 30, 50) | limb | |
| right eddy | `g` | all, after them | limb | |
| throat | `r` | all | core | |
| low crest | `#` | (77, 24, 103, 109), (62, 70, 103, 109), (72, 24, 103, 49), (67, 23, 79, 35) | armor | low eddy |
| left crest | `#` | (0, 48, 30, 109), (0, 76, 65, 109), (0, 0, 24, 109), (0, 63, 39, 109), (0, 73, 41, 109) | armor | left eddy |
| right crest | `#` | (0, 0, 103, 29), (6, 0, 38, 42), (16, 0, 30, 53), (0, 0, 52, 32) | armor | right eddy |
| reefs | `#` | all, last | armor | |

The crests wind round each other: no single rectangle holds one alone. Several pieces of one name, one role and one limb make one part: that is how it is cut here.

- **Eddies**: 23 by 23 each, open outward.
- **Throat**: 34 by 34, between nine reefs with ways of 8 to 9 cells. Shut in while the three crests stand (6 % open in front, 0 elsewhere): only what winds between a crest and the next eddy, 3 to 5 cells, gets there. One crest gone, a third of the circle lies open.
- **What comes off**: an eddy with its crest. The reefs never.

**It turns** round (52, 53), all the time, as Bakunawa does: the way in turns too.

**What is missing in the kit**

- **A steady turn** by so much a tick: `Turn` and `Hide` follow the player.
- **The pull**: a wind toward a point, stronger near it, and that turns: `Do::Wind` blows along a lane. The winds of the Eagle are the nearest.
- **Shots that curve**: planks and boats, white or colored, on a spiral out of the throat.
- The water: thin arcs that wind in while she pulls, out when she gives back, drawn by the code: they say what is about to happen.
- The throat is open only while she pulls: `open` does it.

**Changed from the concept**: the crests are shorter, and each ends on the eddy that shuts the ring, so that breaking one opens something at once: in the drawing the ways between them were too narrow for red, always. Fewer curls of foam; the reefs are plain.
