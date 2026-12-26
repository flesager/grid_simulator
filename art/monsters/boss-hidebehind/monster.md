# The Hidebehind

![The Hidebehind](concept.png)

## Idea

It keeps a mast between you and it, always. Bounce a shot, or make it let go.

## Inspiration

Tall tales of North American lumberjacks, told in camps and written down in the first half of the 20th century (among others by Henry H. Tryon, *Fearsome Critters*, 1939): something that is always behind you, or behind a tree, whichever way you turn; upright like a bear, shaggy, with great claws, and thin enough to hide behind a small trunk. Ours: the drowned masts of a wreck for trees; the hands as what one can hurt; half a face, never the whole of it. A known cartoon shows it as a thin creature of bark and twigs: ours is fur and weed.

## Fight

- **Movement**: it slips from mast to mast, always on the far side of the player. After 6 s without being hit it comes one mast nearer.
- **Attack**: it leaps from behind its mast, along a line, then hides again.
- **Weak points**: its two hands round the mast, **blue**, that can be hit from the front; its back, **green**, only from behind: by a mirror, or once it has let go.
- **Stages**: 1, both hands: it holds on. 2, a hand lost, it changes masts more slowly. 3, both lost, it runs between the masts in the open, and hides badly.
- **What the player must understand**: it is never where you look: use the mirrors.

## To integrate it

- **The mast is not part of it**: one of five or six in the room, planted; a beast and a mast are two bodies.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them.

![Front downward](shape.png) ![A mast](shape-mast.png)

- `shape.txt`: **72 by 83** cells: the beast, front downward, toward the mast it holds.
- `shape-mast.txt`: **19 by 19**: a mast, a body of the room.

Cut by the game's own `drawing.rs`, in a private copy: it loads, facing the four ways and turned.

| Piece | Letter | Within | Role |
|---|---|---|---|
| left hand | `b` | (0, 60, 36, 83) | limb |
| right hand | `b` | all, after it | limb |
| back | `g` | all | core |
| body: half a head, two arms | `#` | all | armor |

- **Seen from above**, where the concept is seen from the front: it must go round its mast, all the way. The concept's upright trunk cannot turn; a round one, from above, can. This is the only thing of the accepted drawing I had to give up: **show it to the user.**
- **The mast** stands in the hollow between its hands: its middle on (36, 63), a cell of air round it. One keeps the other in place: the beast turns round that point, and only that one.
- **Its back view is the same shape**, turned: there is nothing else to draw. In front of who faces it: the mast, both hands, an eye. On its side: the green back.
- **Hands**: 17 by 18 each, open in front. **Back**: 52 by 53, open from behind all along, half open from its sides, hardly in front (10 %).
- **What comes off**: a hand, at the end of its arm. The arm stays.

**What moves.** Round its mast, to keep it between the player and itself: `Move::Hide` does this for the hut: with the pivot on (36, 63), it is the same rule. Then, to another mast: a leap along a line, front first.

**What is missing in the kit**

- **Masts**: five or six bodies of the room, white, that stay, at least 70 cells apart, and 45 from the walls, for it to go round them all.
- **A leap to a chosen point**, the next mast, not to the player: `Do::Aim` aims at the player.
- **Mirrors** on the walls of its room: they are how green gets behind it. Without them the fight cannot be won before both hands are gone.
- Its two hands gone, slower to turn: `every` in `Hide` is enough.
- From the bestiary, the medal: beast and mast together, or it holds nothing.
