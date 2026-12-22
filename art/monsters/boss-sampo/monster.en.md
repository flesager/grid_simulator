# The Sampo

![The Sampo](concept.png)

## Idea

The magic mill that no one stops any more. Its three millstones spit out salt, flour and money, and each one breaks only while it grinds.

## Inspiration

Finnish myth: in the *Kalevala* (rune 10, published by Lönnrot in 1849, public domain), the smith Ilmarinen forges the Sampo: a flour mill on one side, a salt mill on another, a money mill on the third, with a lid of many colors. The mistress of Pohjola locks it in a mountain of copper, where it grows three roots. Later it breaks and falls into the sea.

Mine: the poem does not say what it looks like. I made its three sides into three colored millstones, its roots into the white arms that separate them, and the hub into the lid of a hand mill with its handle and its stars. The furrows are those of real millstones.

Well-known modern version: a recent Finnish game makes it an object to pick up, others an artifact. I found nothing that looks like this rooted mill.

## Fight

- **Movement**: none. Planted in the middle of the room, it turns on its axis by thirds, every six seconds. The player is the one who moves.
- **Shots**: only the millstone turned toward the player grinds; it lights up and fires.
  - **Salt**, **blue** crystals (7 cells): fast, straight, in bursts of three.
  - **Flour**, **green** grains (5 by 10): slow, in a wide cloud.
  - **Money**, **red** coins (10 cells): slow, they bounce once off the walls. Better dodged than broken.
- **Weak points**: the three millstones, **blue**, **green**, **red**, each only while it grinds. At rest, it reflects. Roots and hub always reflect.
- **Feeding the beast**: a millstone that receives another color than its own grinds that too; it then fires twice as much for a few seconds.
- **Stages**:
  1. Three millstones, a third of a turn every six seconds.
  2. Two millstones, every four seconds. The broken one leaves a side without danger, where the player can catch their breath.
  3. Only one: it never stops grinding. Once it is broken, the hub splits and everything falls to pieces, as in the poem.
- **What the player must understand**: choose the order. The millstone broken first is the shot one gets rid of; the one kept for last will be the most furious.

## Level

Levels 5 and 6. The three colors, three different shots, and the right color at the right time, under fire. At level 6: it sometimes changes direction, and the money bounces twice.

## To integrate it

- **Already there**: shapes, colors, a part that reflects while it is protected (close to the ships' shield).
- **Missing**: shots from a boss, one of which bounces; a monster in several parts; turning by thirds. On a grid, a third of a turn is not exact: the three shapes are needed, computed from the drawing rather than by hand. Another way, without turning anything: the body stays fixed and the lit millstone is what changes.
- **Against unfairness**: shots may hit while it turns; give half a second of warning before each turn.
- The millstones are about 60 by 28 cells: red reaches them without trouble.
- Shape: 109 by 103 cells. Not quite symmetrical, because of the roots.
