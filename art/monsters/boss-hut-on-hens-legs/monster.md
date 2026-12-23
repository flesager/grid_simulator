# The Hut on Hen's Legs

![The Hut on Hen's Legs](concept.png)

## Idea

It always turns its back to who looks at it. A leg broken, one can outrun its turn, and see its door.

## Inspiration

Slavic tales. In the forest stands a hut on hen's legs, that turns when it is told to: "Little hut, little hut! Stand with your back to the forest, your front to me." The words are in the tale *Baba Yaga* of Afanasyev's *Russian Folk Tales* (first published from 1855 to 1863; number 102 in today's editions).

Mine: the hut that does the contrary, and a door that is a weak point. The witch stays out of it: it is the house one fights. The horse's head on the ridge, the carved boards and the round log ends are those of real wooden houses of the North.

Well-known modern versions: the hut is in many games and films, mostly as the witch's own, with skulls on a fence. A famous animated film has a house that walks: a heap of iron with a mouth. Ours is a plain log house, no skulls, no witch, no machine.

## Fight

- **Movement**: it stands on two legs and hops at the player: 1.2 s of crouch, then a landing that strikes 20 cells round it. Between hops it turns so that its blind wall faces them: a quarter of a turn in 0.35 s.
- **Attack**: the landing; and a kick along a lane, for who stays close behind its wall for 1.5 s.
- **Shots**: embers, **red**, by the door, at the last stage.
- **Weak points**: the legs, **blue**; the door, **red**, sheltered until a leg is gone.
- **Stages**:
  1. Two legs. One mostly sees its back.
  2. One leg left, it limps: a quarter of a turn in 1.1 s. At 60 cells the player gains on it, and sees the door.
  3. No legs: it sits, spins on itself every 5 s, and the stove spits embers.
- **What the player must understand**: break a leg, then be quicker than its turn.

## Level

Level 19, the last of the chapter of the right moment. It asks for all of it: wait for the hop, break, then run.

## To integrate it

- **Already there**: quarter turns, landings.
- **Missing**: Poses (standing, sitting, one leg gone); Senses for "who looks".
- **Changed from the catalogue**: the legs stick out on the left and right of the walls, not in front and behind. From the front the hut is recognized at once, the door stays free between them, and each leg can be hit from the front, the back and its own side.
- Its back is what one sees most: the same roof and logs, no door, no window.
- The door goes down to the ground: nothing white in front of it.
- **In the game**: one drawing is enough. Seen from above, its door is on one side: it turns whole, by small steps, to keep it away from the player. `shape-back.txt` is not used. The door opens once both legs are gone; it does not kick.
- **To be measured**: the race at stage 2, on bots: door seen 1.5 s out of 4.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, from the top left corner of the file. White is all that is not named.

![Its front](shape.png) ![Its back](shape-back.png)

- `shape.txt`: **104 by 102** cells, its front, standing. `shape-back.txt`: the same size, its back, drawn toward the bottom too: the side it shows most of the time. Both are symmetrical but for the chimney.
- Door, **red**, front only: (36, 40, 68, 77), 32 by 37. Open from the front along all its width: nothing between it and the ground.
- Legs, **blue**: (2, 55, 30, 99) and (74, 55, 102, 99), 28 by 44 each, 14 thick at the thinnest. Open from their outer side, from the front and, for almost half, from behind. The same cells on the front and on the back.
- White: roof (14, 0, 90, 44), walls (21, 13, 83, 74), chimney (63, 4, 75, 24), posts (30, 70, 74, 77), claws (6 cells or so at the tip of each toe).
- **Joints** of the legs: the hips, (24, 60) and (80, 60), hidden behind the logs.
- **Sitting**: take both legs away; the walls then go down to row 77. **One leg gone**: take one away, and let it lean by drawing only.
- **It turns** by quarters around (52, 51). From the sides, the front or the back shape turned by a quarter does well enough: a roof is a roof.
- **Changed from the concept**: 5 % smaller; shanks twice as thick (blue would not have held on them), toes shorter; fewer lines on the wood and the roof.
