# The Kelpie

![The Kelpie](concept.png)

## Idea

Who touches it is carried off to its pool. Its bridle can only be reached from behind.

## Inspiration

Scottish folklore: the water horse, that lures a rider and drowns them. Its power is in its bridle: who takes it is its master. In the tale of the Laird of Morphie, cutting its bridle puts it in one's power (University of Aberdeen, Elphinstone Institute). Ours: the bridle tied in a knot behind its neck, its loose ends in the wind; the mane like weed, that drips; the scales of a hide that holds who touches it. No known statue or picture is copied. This is told, not worshipped.

## Fight

- **Movement**: it gallops through the player, or cuts their circle.
- **Attack**: whoever touches it sticks to it, and is dragged to its pool: 2.5 s to break the knot from there, or lose a point in the water.
- **Weak points**: the knot of its bridle, **blue**, on its withers, open from above and behind; then its back, **green**.
- **Stages**: 1, bridled: head, neck and legs reflect. 2, the bridle broken, it bolts, and no longer drags anyone.
- **What the player must understand**: let it take you, and break the bridle before the water.

## To integrate it

- **Seen from its side**, as the Weathercock is: a horse from above is not a horse any more (I drew it, and threw it away). It runs to the left or to the right, mirrored; for up and down, turned a little, no more.
- The straps on its head are drawn only: the knot is the target.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them.

![Front downward](shape.png) ![Mirrored](shape-right.png)

- `shape.txt`: **90 by 109** cells, front downward: its head to the front, its back to the left. Turned to go left (`Side::Left`), it stands on its feet, 109 by 90.
- `shape-right.txt`: the same, mirrored: turned to go right, it stands on its feet.

Both cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned.

| Piece | Letter | Where, in `shape.txt` | in `shape-right.txt` | Role |
|---|---|---|---|---|
| knot | `b` | (17, 34, 34, 67) | (56, 34, 73, 67) | limb |
| back | `g` | (33, 23, 57, 62) | (33, 23, 57, 62) | core |
| body | `#` | all the rest | all the rest | armor |

- **Knot**, with its loose ends: 17 by 33. Open from behind (94 %) and from above its back (85 %); not at all from the front nor from below.
- **Back**: 24 by 39, along its spine. Open from above its back once the knot is gone (90 %; 18 % before). From behind, the tail hides it.
- **What comes off**: the knot, alone. Nothing hangs on it. The straps on its head are drawn lines, and stay.
- **The middle to turn round**: (45, 55).

**What moves.** It runs to the left or to the right, with its head up or down by 20 degrees at most: 13 poses of 240. Never upside down, never on its tail: to go up or down the room, it zigzags.

**What is missing in the kit**

- **Changing from one shape to the other** when it turns back: a mirrored body. The kit turns, and never mirrors. Two ways: two bodies, one of them away (`spares` does nearly this), or mirroring the parts in place, 90 - x. Beware: cut from the two files, the parts do not come in the same order (body, knot, back; then body, back, knot): match them by name, and carry over what each has lost.
- A run along its room with a bound on its lean: `Bolt` runs away, `Prowl` goes round; neither charges through the player.
- **The drag**: Echo held to a part, carried along, let go when the knot breaks. The hand of the ahuizotl needs the same link.
- Its pool: a place in the room where the drag ends.

**Changed from the concept**: 13 % smaller, to fit in 110. A shorter mane, that no longer covers the knot; the tail held low, for the knot to be open from behind; the loose ends thicker; the straps dark instead of blue, for blue only to show where it can be hit.
