# Bakunawa, the Swallower of Moons

![Bakunawa, the Swallower of Moons](concept.png)

## Idea

A sea serpent coiled around the last moon. The other six shine in its belly; the player must make it give them back, then use the seventh.

## Inspiration

Folklore of the Philippines (Visayas): the sky had seven moons, and the Bakunawa, a sea serpent, swallowed six of them. During eclipses, people beat drums and pans to make it spit out the last one. The tale of the seven moons was published by Fernando Buyser in 1913; a Spanish account of 1731 already describes the din.

Mine: the moons that show through its skin, the body as a dial around the last one, and above all the moon that reflects: it receives one light and sends back another, it is an **exchanger**. The noise of the tale becomes here what it is: waves.

Well-known modern versions: it appears in a few games, most often as a dragon or a weapon. Ours starts from the tale, and the ring and the colored moons come from none of them. Worth knowing: it is not a god people pray to, but the tale is very much alive in the Philippines; it is treated here with respect, keeping its name and its story.

## Fight

- **Movement**: the ring turns slowly around the moon, head first. The center does not move.
- **Shots**: its mouth passes in front of the player and spits **crescents** (5 by 11), **blue** or **green**, that fly in a curve. A wave of their color breaks them. It fires one for each moon still in its belly.
- **The tide**: every two turns, the moon pulls the water: a great pale wave crosses the room and pushes the ship, without wounding.
- **Weak points**: six moons, two **blue**, two **green**, two **red**, in any order; then its throat, **violet**.
- **Stages**:
  1. The six moons. Each one, once freed, joins the one in the center, which grows a little. The serpent grows restless and turns faster.
  2. Its belly empty, its body falls away in scales. Only the head is left, circling the moon, now large and full: an exchanger from **red to violet**.
  3. It opens its mouth to swallow the moon. The player must fire red at the flat face of the moon, so that violet leaves on the other side, at the same angle, into its throat.
- **What the player must understand**: the moon is a mirror. Stand to the left of its face when the head is to the right, and the other way round.

## Level

Levels 7 and 8. Violet and the exchanger, as with the Great Ear, but here the target is what moves: the player must choose the moment, not only the place. At level 8: the head changes direction, and the crescents come in pairs.

## To integrate it

- **Already there**: shapes, colors, violet, the exchanger from red to violet, reflected shots.
- **Missing**: shots from a boss, in a curve; the wave that pushes; parts that slide along a circle; an exchanger in the middle of the room, that appears or grows during the fight.
- **A trick**: moons and segments are nearly round. They can slide along the circle without ever turning; only the head needs a few orientations.
- **Why the body must fall away**: red (a wave of 66 cells) hardly passes through a narrow opening. Through the ring, it would not reach the moon.
- **To be measured**: the face of the moon is 20 cells wide in `shape.txt`. That is small for an exchanger (the known test is 96 wide, and a narrow face sends in every direction). Plan at least 50 to 60 cells at stage 3: the ring is gone, there is room.
- The moon does not touch the body: this is meant, it is not part of it. In `shape.txt`, the dark line at the bottom is its active face.
- Shape: 126 by 109 cells, in two pieces, not symmetrical.
