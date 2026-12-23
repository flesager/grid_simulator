# The Claw Machine

![The Claw Machine](concept.png)

## Idea

A claw hangs over the room. Its shadow says where it drops, and it only breaks on the ground.

## Inspiration

An object: the fairground machine that never lets go of anything.

Mine: the player is the toy; the room is the cabinet, with its bulbs, its rails and its pile of plush.

No brand, and no known toy: the plush are a hare, a fish and a star, drawn for this.

## Fight

- **Movement**: the shadow slides after the player at 0.7, on two axes, one after the other, with the machine's jerks.
- **Attack**: it stops, the ring under it fills for 1 s, the claw drops. One drop in two is ahead of the player. On the ground it is stuck for 2.5 s. If it missed, it takes a plush or a gift box from the pile: next time it drops that first, which rolls and bounces once. The gift is **green**.
- **Weak points**: three prongs, **blue**; the motor, **green**.
- **Stages**:
  1. Three prongs; each one broken leaves a side of the ring open.
  2. No prongs, the motor hangs low; it drops twice in a row.
- **What the player must understand**: watch the shadow, not the claw.

## Level

Level 11. It opens the chapter of the right moment: a target that is there only 2.5 s at a time.

## To integrate it

- **Already there**: `drop_from_above` (Humbaba's trunks) nearly does it.
- **Missing**: Under, in its simplest form: a body out of the waves' reach, a shadow, a landing.
- **Changed from the catalogue**: the claw is seen a little from the front, not from right above, from where three prongs look like a propeller. The motor is above, a prong on each side, the third toward us; the ways out are on both sides of the third one, and 18 to 20 cells wide.
- **How it closes**: each prong hangs on a hinge of the hub, bends once and ends in a point. The three points stand on one circle; when the hinges turn, they meet under the hub.
- The motor shows from the start, above the prongs. In stage 1 it is sheltered: it needs a sign for that, for example its louvers shut.
- The zone it drops on is a circle in the game (radius 32), drawn here as an ellipse. The cable, the trolley, the rails and the pile do not stop the waves.
- **To be measured**: whoever is caught between the prongs must have a way out.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, from the top left corner of the file. White is all that is not named.

![In the game's cells](shape.png)

- `shape.txt`: **88 by 87** cells, exactly symmetrical, on the ground, prongs open.
- Prongs, **blue**: left (0, 32, 28, 82), right (60, 32, 88, 82), 28 by 50 each, about 15 thick; front (35, 48, 53, 87), 18 by 39. The side ones are open outward all along, the front one from the front. They do not touch each other: three groups of `b`.
- Motor, **green**: (26, 3, 62, 37), 36 by 34. Open from both sides (85 %) and from behind (72 %), on each side of the cable's plug.
- Hub and hinges, white: (24, 36, 64, 49). Plug, white: (39, 0, 49, 5).
- **Joints**, if the prongs are to close: (29, 41) and (59, 41) for the side ones, (44, 45) for the front one, which only gets shorter. Closed: each side prong turned by about 32 degrees inward, not drawn yet.
- Between the front prong and a side one, 19 to 22 cells: the ship, 8 long, can get out on both sides.
- **Changed from the concept**: a narrower plug on the motor. In stage 2, the motor and the hub alone: take the prongs away.
