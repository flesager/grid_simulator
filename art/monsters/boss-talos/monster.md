# Talos

![Talos](concept.png)

## Idea

He is too tall for the screen: all one sees of him is two feet of bronze, stepping. Only the foot that bears his weight can be hurt.

## Inspiration

Greek myth. Apollonius of Rhodes, *Argonautica*, 4.1638 and after: the man of bronze strides round Crete three times a day, invulnerable but for a blood-red vein by the ankle, under a thin skin; he grazes it on a rock, and what runs out is like melted lead. Apollodorus, *Library*, 1.9.26: a single vein, from the neck to the ankles, closed by a bronze nail. This religion is no longer practiced in that form.

Mine: seen from right above, only his feet matter; the plate over the vein; the hot bronze that stays on the ground; the pattern of his knee guards.

Well-known modern versions: a famous film of 1963 shows him as a green statue with a helmet and a sword, that is emptied by its heel; a series of games uses the name for something else. The nail comes from Apollodorus, not from the film: here it is a round nail in a bare vein, one never sees more of the giant than his feet, and he is not green.

## Fight

- **Movement**: he walks. The feet never land nearer than 16 cells to each other or to a wall.
- **Attack**: the shadow of the raised foot grows for 1.1 s, the foot comes down, its whole surface strikes, and the ground cracks round it. Then all his weight is on it for 2.5 s, while the other one rises, out of reach. He steps on the player, or ahead, then across their way.
- **Weak points**: the plate over each heel, **blue**; under it the vein, **red**.
- **Stages**:
  1. The two blue plates.
  2. The vein, on both heels in turn: hot bronze runs out and stays on the ground for 4 s.
  3. One foot drained, he drags it: it no longer rises, and the other one comes down twice as often.
- **What the player must understand**: the foot that bears the weight is the one to hit, not the one that threatens.

## Level

Level 15, a large one. After the claw, a second lesson of shadow, with two bodies at once.

## To integrate it

- **Already there**: plates, strikes, landing (the Claw Machine).
- **Missing**: Several (two bodies, each with its place and its state, one fight).
- **What the drawing shows**: on the left, the foot that bears, its plate gone, its vein bare; on the right, the raised foot, drawn a little larger, its plate still on, over its shadow.
- **Hot bronze** is drawn dark with a bright edge, never as a bright red part: it does not break, it burns.
- **In the game**: the plate is the rim of the heel, 12 rows of it; the vein shows under it from the start, dark until both plates are gone. The bronze does not stay on the ground: it drips from the raised foot, as shots.
- **To be measured**: shutting in. A foot lands only if the player's cells still reach the way in.
- Only the foot that bears stops the waves. The raised one is a shadow for them.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, from the top left corner of the file. White is all that is not named.

![His feet](shape.png) ![The vein](shape-vein.png)

- `shape.txt`: **128 by 94** cells: his two feet, exact mirrors of one another, 16 cells apart, in two pieces on purpose. Each is a body of its own: the left one (0, 0, 56, 94), the right one (72, 0, 128, 94). Give each its place, its height and its state.
- Plates, **blue**: (12, 0, 48, 22) and (80, 0, 116, 22), 36 by 22. Open from behind along all their width, and from both sides (82 %).
- `shape-vein.txt`: **36 by 32** cells: what a broken plate leaves: the vein, **red**, with the nail in white. Laid at (12, 0) on the left foot, at (80, 0) on the right one, in place of the plate and of the bronze below it. It then is open from behind along all its width, and partly from both sides.
- **Where he walks from**: the ankle, (30, 42) in the left foot, is the point to follow.
- **Changed from the concept**: nails only on the big toes, a plainer edge to the knee guards.
