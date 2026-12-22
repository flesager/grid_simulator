# Koschei's egg

![Koschei's egg](concept.png)

## Idea

A chest on duck feet, with a hare's ears sticking out. Inside, the hare; inside again, the egg; in the egg, a needle.

## Inspiration

Russian tale: the death of Koschei the Deathless is hidden far from him, in an egg, in a duck, in a hare, and in some versions in a chest buried under an oak; the needle in the egg comes from other versions of the tale. Alexander Afanasyev published several of them in the 19th century (public domain).

Mine: the nested boxes turned into a single small beast, one color for each layer.

Koschei himself, the gaunt old man often used by games and novels, does not appear.

## Fight

- **Movement**: it trots in a straight line and turns back at the walls. It does not attack: it gets in the way.
- **Weak points**, from the outside in: the **red** chest, the **green** hare, the **blue** egg.
- **Stages**: each broken layer uncovers the next, smaller and faster. The hare flees from the player; the egg rolls.
- With the egg broken, the needle snaps and the wave of its death goes out all around: it hurts the blue enemies nearby.
- **What the player must understand**: the order of the colors, written on the enemy. It is training for the final boss.

## Level

Levels 5 to 10, in wide passages. With only two layers (hare and egg), it can come as early as level 3.

## To integrate it

- **Already there**: a structure closed inside another is reached by nothing as long as the other one holds; the death wave of enemies.
- **Missing**: three nested structures that move together, and a speed that changes with each layer.
- **To be tuned**: the layers are thin (3, 2, then 5 cells). Red, a long wave, goes around without stopping much: give the chest little strength.
- The iron corners and the feet (`#`) fall with the chest. The ears (`g`) stick out: as long as the chest holds, they must be drawn only, like `o`, or the hare could be hurt through the chest.
- Shape: 15 by 15 cells, symmetrical.
