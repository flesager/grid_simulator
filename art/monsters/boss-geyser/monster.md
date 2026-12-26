# The Geyser

![The Geyser](concept.png)

## Idea

Five vents go off in an order that repeats, one longer each time. They are the arms of one old starfish, and its eyes give the next one away.

## Inspiration

Two natural things in one: hot springs, with their steps of stone and their colored water, and starfish, that have five arms, hundreds of small feet, and knobs on their backs. Ours: the beast that has lain so long under the springs that they come out through it; the vents at the tips of its arms, a size and a color each; its tired face, that has done this for ten thousand years. Known starfish of cartoons and games are smooth and pink with shorts, or a jewel with no face: ours is stone, grey, bent like a swimmer, with chimneys for hands.

## Fight

- **Movement**: none: planted in the middle. It turns slowly on itself, a tenth of a turn at each tune.
- **Attack**: the tune. Before each jet, the same gesture: *its eyes go to the arm, its cheeks fill, the arm swells from the root to the tip*, 0.9 s; then the water falls on a circle of ground ahead of that arm. It starts with two arms, and adds one each time it has been played whole.
- **Weak points**: what shows in the mouth of each vent: two **blue**, two **green**, one **red**, open outward.
- **When**: the last arm of the tune stays open and limp for 3 s, the beast out of breath, eyes shut. The others are shut then: their rims close.
- **Stages**: an arm broken falls silent, and the tune goes round without it; it frowns more. With one arm left, it only has one note, and plays it faster and faster.
- **What the player must understand**: remember the order; the last one is yours. Its eyes help, but they only look one step ahead.

## To integrate it

- **From all round**: the five vents point five ways, 72 degrees apart, and are open outward: there is no blind side.
- **In the concept**: the lower right arm throws; the upper right one swells, it is next. The marks in the circles count the order: they are for the first tune only, to teach it.
- **Parts**: one body, five arms that can each take three states (at rest, swollen, limp): the swelling can be a drawing of its own, or only a shake and a light line. Eyes and cheeks are drawn over it by the code: two discs that slide, no new shape.
- **Without telling colors apart**: the wider the vent, the longer the wave, as in the Organ the level before.
- Two sketches came first (`target/design/geyser.png`): the same beast stiff, and a choir of five stone jars, each with its mood; the choir was blind from behind, and five beasts rather than one.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them.

![In the game's cells](shape.png)

`shape.txt`: **108 by 110** cells, not symmetrical. Cut by the game's own `drawing.rs`, in a private copy: it loads, facing the four ways and turned.

| Piece | Letter | Within | Role | Falls with | Middle of its mouth |
|---|---|---|---|---|---|
| red arm | `r` | all | core | | (45, 101) |
| high arm | `g` | (0, 0, 80, 40) | core | | (35, 10) |
| right arm | `g` | all, after the high one | core | | (98, 77) |
| left arm | `b` | (0, 40, 40, 80) | core | | (9, 58) |
| upper arm | `b` | all, after the left one | core | | (93, 21) |
| red rim | `#` | (26, 89, 66, 110) | armor | red arm | |
| high rim | `#` | (20, 0, 54, 23) | armor | high arm | |
| right rim | `#` | (84, 60, 108, 92) | armor | right arm | |
| left rim | `#` | (0, 40, 18, 70) | armor | left arm | |
| upper rim | `#` | (77, 8, 108, 36) | armor | upper arm | |
| body | `#` | all | armor | | |

- **Mouths**: blue 19 by 19 and 17 by 18, green 22 by 20 and 19 by 22, red 30 by 17. Each is open outward, whole, and from one more side.
- **What comes off**: a mouth with its rim. The stump of the arm stays, stone.
- **It turns** round (56, 53), slowly: the face turns with it. Keep it within 30 degrees each way, or let the code draw the face upright.
- **The eyes**, for the code to move: two discs of radius 7 at (46.5, 47) and (65.5, 47), white, their lids over the upper half; a pupil of radius 3. In the shape they look down. To look at an arm, paint the lower half white again and set the pupil 3 cells toward it.

**What is missing in the kit**

- **A tune that grows**: an order drawn at random, played whole, one longer each time; the last arm open after it. `Play::notes` has room for it: five arms, three bits each.
- **The gesture**: one arm that warns, not the whole boss: a swelling can be a light line and a shake of that part alone.
- **Water that falls on a circle** ahead of the arm: a strike at a point: from the middle through the mouth, 40 cells further. `Ground` has nothing at a set point of the body.
- The jet and the steam: drawn by the code; the jet as in the concept, 25 cells long.

**Changed from the concept**: the arms are all the same at rest; the colored part is deeper, so as to be hit from the side too; a straight face.
