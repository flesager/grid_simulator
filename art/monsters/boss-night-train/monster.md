# The Night Train

![The Night Train](concept.png)

## Idea

It runs on rails that light up before it. Only its last carriage can be uncoupled.

## Inspiration

A theme: phantom trains are told of wherever there are railways. No tale in particular.

Mine: the rails that draw themselves on the ground, the fight from tail to head, the firebox that ends up in front.

Modern versions: trains with a face, magic trains and ghost trains with skulls are many in films, games and toys. This one has no face, no skull and no name: one lamp, one chimney, plain roofs. The engine is of no real model.

## Fight

- **Movement**: rails appear on the ground, a loop in the room, 1.2 s ahead of the engine. Two loops, then it slows for 3 s, as in a station: the time to fire. Then new rails, through where the player is. One loop in two is run the other way.
- **Attack**: the engine wounds in front; the carriages only shove.
- **Weak points**: the last carriage only; then the firebox, **red**, behind the engine.
- **Stages**:
  1. Five carriages, from the tail: **blue**, **green**, **red**, **blue**, **green**. Each one gone, the train is shorter and faster, 0.6 to 1.0.
  2. The last one gone, the engine runs backward: its firebox comes first.
- **What the player must understand**: cross behind it, and work from the tail.

## Level

Level 5, a large one. The first boss that fills the room, and the first with an order, simple to read: from the end.

## To integrate it

- **Already there**: rushes; sheltered parts.
- **Missing**: Chain (each body follows the path of the one before, 16 directions drawn ahead of time); Traces (rails: drawn, harmless).
- **Sheltered or not**: a sheltered carriage is dark and held by two white straps with rivets; when its turn comes the straps fall, it lights up, and two white lamps burn at its end. So it reads without telling the colors apart.
- **In the game**: three carriages, blue, red, green from the tail: five made it longer than its room. No straps: a sheltered carriage is dark. The engine throws a spark now and then, at who stays by the walls.
- **To be measured**: never shut in. Inside a closed loop, the gaps between carriages are the way out, and it never stops as a ring. Ticks: 5,600 cells of wall that shift nearly every tick.
- **Changed from the catalogue**: the engine is 67 by 31 cells instead of 28 by 46: with a firebox of 28, a shorter one had no room for its boiler and wheels. The straps are new. The drawing is at a smaller scale than the others, to show the whole train: compare with the ship.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, from the top left corner of the file. White is all that is not named.

![The engine](shape.png) ![A carriage](shape-carriage.png) ![Sheltered](shape-carriage-sheltered.png)

Three drawings, each exactly symmetrical, front downward:

- `shape.txt`: the engine, **32 by 68**. Firebox, **red**: (1, 0, 31, 28), 30 by 28, at its rear, wholly open from behind and from both sides. The rest is white.
- `shape-carriage.txt`: a carriage that can be broken, **26 by 48**. Its body, **blue**: (0, 5, 26, 43), 26 by 38, wholly open on both sides. Gangways, white: (8, 0, 18, 5) and (8, 43, 18, 48).
- `shape-carriage-sheltered.txt`: the same while another follows it, **30 by 48**: two white straps, (0, 10, 30, 16) and (0, 32, 30, 38). It is 2 cells wider on each side.
- The colors of the five carriages, from the tail: b, g, r, b, g. Only blue is drawn: read `b` as the letter wanted. A **red** carriage is 26 wide and 38 long: take it from the side.
- **Joints**: each piece follows the rails by its own middle, turned along them: (16, 34) for the engine, (13, 24) for a carriage, (15, 24) if it is sheltered. From middle to middle: 52 cells between carriages, 62 from the engine to the first one. That leaves 4 cells between two gangways, 14 between two bodies.
- **Changed from the concept**: the wheels of the carriages and the tail lamps are gone from the cells: white on the sides, they would have shut in half of the color. They can be drawn under the body. The coupling is drawn only.
