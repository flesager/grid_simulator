# The Snowman

![The Snowman](concept.png)

## Idea

Three balls of snow, a face drawn by a child who was cross. Cut the road of those who mend him.

## Inspiration

A custom, no tale: children everywhere where there is snow. Ours: seen from right above, three balls one on the other, each worn in its color; the small ones that mend him. **No hat, no scarf, no buttons, no smile**: known snowmen of films and songs have them, this one has two unequal eyes, a frown, a carrot and two twigs.

## Fight

As in `target/design/bosses6.md`. In short:

- **Weak points**: four quarters of the outer ball, **red**; two halves of the middle one, **green**; the head, **blue**. From outside in.
- **Without its colors**: a ring is a color, always in that order.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side.

![The three balls](shape.png) ![Two balls high](shape-high.png) ![A snow child](shape-child.png) ![A heap](shape-heap.png)

| Piece | Letter | Within, `shape.txt`, 105 by 92 | Within, `shape-high.txt`, 75 by 61 | Role | Falls with |
|---|---|---|---|---|---|
| back left, back right | `r` | (0, 0, 52, 46), (52, 0, 105, 46) | | limb | |
| front left, front right | `r` | (0, 46, 52, 92), all after it | | limb | |
| left half, right half | `g` | (0, 0, 52, 92), all after it | (0, 0, 37, 61), all after it | limb | |
| head | `b` | all | all | core | |
| carrot | `#` | (40, 36, 65, 58) | (25, 21, 50, 43) | armor | head |
| back snow, front snow | `#` | (46, 0, 59, 9), (46, 82, 59, 92) | | armor | back left, front left |
| left twig, right twig | `#` | (0, 30, 30, 60), (75, 30, 105, 60) | (0, 15, 15, 45), (60, 15, 75, 45) | armor | left half, right half |
| snow | `#` | all, last | all, last | armor | left half |

Same names, same order, in the two files, for what is in both. Point, the middle of the head: (52.5, 45.5) and (37.5, 30.5).

- **Sizes**: a quarter 45 by 45, 15 deep, 88 to 91 % open outward; a half 29 by 57, 16 deep; the head 27 across. Balls of 90, 57 and 27 across.
- **A ring shuts the next one in**, by itself: a quarter gone opens a quarter of the green ball, and no more. No rule needed.
- **Seams of one cell of air** cut the balls: no wave gets through.
- **A quarter mended**: whole again at once, with a puff: never over Echo; the moat keeps her off.
- **Left out**: his shadow, two balls high; the isle he leaves behind (the ground only).
- **A snow child**, 18 by 22: body `#`, ball `r` (2, 11, 16, 22), 14 by 11, open in front and on its sides. *Read `r` as `g` or `b`.* The ball was made larger than asked, or nothing could hit it; it is still under 18 and 20 for green and red: they come in numbers, and one hit is enough. Without the ball, on their way back, the white cells alone.
- **A heap**, 30 by 30, white: a body of the room.
