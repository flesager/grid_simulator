# The Rat King

![The Rat King](concept.png)

## Idea

Six rats tied by their tails. It goes where most of them pull: choose whom to cut.

## Inspiration

Germany above all: *Rattenkonig*, rats found with their tails knotted, told of since the 16th century (1564 is the date given). The largest, 32 black rats, was found in a chimney at Buchheim in 1828, and is kept in the museum of Altenburg. **That frost ties them** is one explanation among others (dirt, blood, narrow nests), and none is proven; some doubt that it happens at all. `bosses6.md` says "some say": right. **Ours**: the ball of ice, the pull. No crown, no human king, nothing of the *Nutcracker* or of a later work.

## Fight

As in `target/design/bosses6.md`. In short:

- **Weak points**: the rats, two **blue**, two **green**, two **red**, none facing its own color; then the knot, **red**, when it is bare.
- **Without their colors**: blue, one stripe along the back; green, bars across; red, two dark patches.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side.

![Tied](shape.png) ![Bare](shape-bare.png) ![A rat alone](shape-rat.png) ![Green](shape-rat-green.png) ![Red](shape-rat-red.png)

One body, two states, laid one over the other as they are: 104 by 119, point (52, 60), the middle of the knot.

| | Letter | Bounds | Role |
|---|---|---|---|
| back left | `r` | (0, 26, 35, 57) | limb |
| front left | `b` | (0, 63, 35, 94) | limb |
| knot | `#` | (30, 36, 77, 85): the ball, 34 across, and the six tails | armor |
| heart | `r` | only in `-bare`: (37, 46, 66, 75), 29 across | core |
| back | `b` | (38, 0, 66, 37) | limb |
| front | `g` | (38, 84, 66, 119) | limb |
| back right | `r` | (69, 26, 104, 57) | limb |
| front right | `g` | (69, 63, 104, 94) | limb |

- **Same order** in both, the heart after the knot. The rectangles to cut them are in `target/design/draw/trial_31b.rs`.
- **The rats' ring**: each lies 60 degrees from the next, its rump 23 cells from the middle, its nose 60. Clockwise from behind: b, r, g, g, b, r. With two of each color and none facing its own, two neighbors must be alike: here the two green ones.
- **The bare heart** is seen between two rats, along the tails; wide open where one is missing. White tails stay when a rat goes: they still tie it.
- **A rat torn off**: 28 by 52 with its tail, `b`, and the same in `g` and `r` with their marks; point (14, 34). In the ring it is the same rat, turned.
