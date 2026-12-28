# The Shadow Hands

![The Shadow Hands](concept.png)

## Idea

Not the hand: the lamp.

## Inspiration

The shadow of a hand on a wall, that makes a beast. Checked, and **to correct in `bosses9.md`**: the shows of the 18th century (Seraphin's, Paris, 1770s) were played with *cut-out figures*, not with hands. Hand shadows were a pastime by candlelight; the best known book of them is of 1859 (H. Bursill, *Hand Shadows to be Thrown upon the Wall*), and the stage had them late in the 19th century. So: *from the fairs of the 19th century*. **Ours**: gloves with nobody in them, their cuffs empty; the palm that has burst open; each pose is drawn from what a hand can do, none from a printed plate. Two loose hands are an old image and in many games: ours are dark, sewn, *hollow at the wrist*, have no face or eye in the palm, neither point nor clap, and never strike by themselves.

## Fight

As in `target/design/bosses9.md`. In short:

- **Weak points**: the seam in the palm, left **blue**, right **red**; then a second seam on the back of the one that is left, **green**.
- *Each beast shows the palm on another side*: the dog in front, through its mouth; the bird in front, on both sides of its beak; half a crocodile on the inner side, where the other half is.
- In the dark they feel about before them, their cuffs undone: **bare from behind**. One goes round them.
- Three black shadows on a lit floor: *a dog, a bird, two jaws*. The hand has the outline of its shadow.

## Letters and colors

- `b`, `r`, `g` the seams; `#` edges, stitches, brass, flame; `o` leather. In the shadows `o` is the shadow itself, `#` its eye.
- **Without color**, as in the last chapter: blue, thin lines; green, three bars; red, two wide bars. **Shut**, what is to come is told by small studs in a pale plate, out of reach: one for blue, three for green, two for red.
- **Light**: the flame is ivory, (243, 236, 220), never yellow: in stage 3 it is less than 20 cells from the green seam.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 60.

![Shut](shape.png) ![The dog](shape-left-dog.png) ![The bird](shape-right-bird.png) ![Half a crocodile](shape-left-jaw.png) ![In the dark](shape-right-grope.png) ![The lamp in its fist](shape-left-green-lamp-bare.png) ![The lamp](shape-lamp.png) ![The shadow of the dog](shape-shadow-dog.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 80 by 72 | (40, 30) | left glove, flying, shut |
| `shape-left-dog` | 80 by 72 | (40, 30) | `b` (30, 21, 50, 38), 20 by 17: **through the open mouth**, front 70 %, all else 0 |
| `shape-left-bird` | 80 by 72 | (40, 30) | `b` (30, 20, 51, 39), 21 by 19: front 48 % (its thumb hangs in the middle: aim beside it), aslant in front 40 % |
| `shape-left-jaw` | 80 by 72 | (40, 30) | `b` (30, 19, 50, 38), 20 by 19: right 74 %, the inner side |
| `shape-left-grope` | 80 by 72 | (40, 30) | `b` (30, 21, 50, 39), 20 by 18: behind 70 %, aslant behind 50 % |
| `shape-left-green` | 80 by 72 | (40, 30) | shut, green to come (the left glove is the last) |
| `shape-left-green-dog` | 80 by 72 | (40, 30) | `g` (30, 18, 50, 40), 20 by 22: front 80 % |
| `shape-left-green-bird` | 80 by 72 | (40, 30) | `g` (29, 19, 51, 41), 22 by 22: front 55 % |
| `shape-left-green-grope` | 80 by 72 | (40, 30) | `g` (30, 20, 50, 42), 20 by 22: behind 90 % |
| `shape-left-green-lamp` | 80 by 72 | (40, 30) | stage 3: it walks on two fingers, the lamp in its fist; shut |
| `shape-left-green-lamp-bare` | 80 by 72 | (40, 30) | the same, cuff undone. `g` (29, 20, 50, 42), 21 by 22: behind 86 % |
| `shape-right` | 80 by 72 | (40, 30) | right glove, shut, an eighth larger |
| `shape-right-dog` | 80 by 72 | (40, 30) | `r` (27, 17, 53, 41), 26 by 24: front 81 % |
| `shape-right-bird` | 80 by 72 | (40, 30) | `r` (27, 18, 54, 42), 27 by 24: front 59 % |
| `shape-right-jaw` | 80 by 72 | (40, 30) | `r` (27, 17, 53, 41), 26 by 24: left 83 %, the inner side |
| `shape-right-grope` | 80 by 72 | (40, 30) | `r` (27, 19, 53, 43), 26 by 24: behind 85 % |
| `shape-right-green` | 80 by 72 | (40, 30) | shut, green to come (the right glove is the last) |
| `shape-right-green-dog` | 80 by 72 | (40, 30) | `g` (30, 18, 50, 40): front 80 % |
| `shape-right-green-bird` | 80 by 72 | (40, 30) | `g` (29, 19, 51, 41): front 55 % |
| `shape-right-green-grope` | 80 by 72 | (40, 30) | `g` (30, 20, 50, 42): behind 90 % |
| `shape-right-green-lamp` | 80 by 72 | (40, 30) | shut |
| `shape-right-green-lamp-bare` | 80 by 72 | (40, 30) | `g` (30, 20, 51, 42): behind 86 % |
| `shape-lamp` | 30 by 30 | (15, 15) | lit, its shutter open 104 degrees toward the front. In two pieces, the flame stands free |
| `shape-lamp-shut` | 30 by 30 | (15, 15) | shut: brass all round |
| `shape-lamp-out` | 30 by 30 | (15, 15) | blown out |
| `shape-shadow-dog` | 35 by 63 | (16, 31) | a shadow, on the floor, no body; its neck goes back to the hand |
| `shape-shadow-bird` | 46 by 31 | (23, 15) | a shadow, some 30 round, wings 46 |
| `shape-shadow-jaw-upper` | 200 by 43 | (100, 24) | a shadow, half the crocodile, teeth to the front; the gap round (30, 8) from the point, 48 wide |
| `shape-shadow-jaw-lower` | 200 by 43 | (100, 24) | the other half; to be laid head to head: mirror it top to bottom, *not* turned, or the two gaps do not meet |

## Joints and centers

- Each glove is a body; its point is the middle of its palm. Fingers to the front.
- **The lamp turns round its point**: turn the open side to the hand that plays. In the fist of stage 3 it is 26 cells in front of the point, and drawn smaller.
- A shadow lies on the line from the lamp through the hand; the dog's neck should end at the hand's fingers.
- The two jaws: upper as it is, lower mirrored top to bottom, 36 cells between their points when they are shut.

## To integrate it

- It has: bodies that fly, runs, strikes, `embers.rs`.
- It lacks: the lamp with a shutter, the strike in the shape of jaws. **The shadows are not to be loaded as bodies** (their dark cells would become armor): draw them flat, black on a floor lit by the lamp; no outline, *only the late one is hollow*.
- Sizes: shut 37 by 50 (left) and 42 by 56 (right), cuff included (38 by 34 said the text); poses up to 80 wide, for wings and ears. The box is that of the largest pose.
- `MIRRORED` can make all `right-green` files out of the `left-green` ones.
- `shape-*-lamp-bare` is for the 2 s after a beast, if stage 3 should have them; when the lamp is out, use `grope`.
- By design the open mouth of the dog faces the one it runs at: from there one is in its lane.
