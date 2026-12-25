# The Birdcage

![The Birdcage](concept.png)

## Idea

A bird behind bars. Blue goes through the fine ones; green needs the wide side.

## Inspiration

An object, and what a grate does to waves: it lets through those shorter than about twice its gaps. Ours: a cage as a lesson. The bird is no known one: a crested parrot of no real kind, that is not angry, only bored.

## Fight

- **Movement**: the cage hangs, and swings across the room. It turns a quarter every 4 s, its bars rattling 0.7 s before.
- **Shots**: seeds, **blue**, by fans of three, through any side.
- **Weak points**: four hinges, **blue**, one at each corner; the bird, **green**.
- **Stages**: the bird can be hit from the start through the wide sides (left and right). Each hinge broken takes the bars of its corner with it, and the cage stays open there.
- **What the player must understand**: the finer the bars, the shorter the wave that passes.

## To integrate it

- **What is solid**: only the posts, 6 cells, the hinges, 14, and the bird. The bars that rise to the ring are drawn only.
- **Changed from the catalogue**: the bird is green only (blue, green, then red there): the table says blue and green, and the hinges are blue already.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them.

![In the game's cells](shape.png)

`shape.txt`: **102 by 94** cells, exactly symmetrical, in several pieces on purpose. Cut by the game's own `drawing.rs`, in a private copy: it loads, facing the four ways and turned.

| Piece | Letter | Within | Role | Falls with |
|---|---|---|---|---|
| hinge 1 to 4 | `b` | the four quarters: (0, 0, 51, 47), (51, 0, 102, 47), (0, 47, 51, 94), (51, 47, 102, 94) | limb | |
| posts 1 to 4 | `#` | the same four quarters | armor | the hinge of their quarter |
| bird | `g` | all | core | |
| beak, eyes, claws | `#` | (30, 18, 72, 78), **before the posts in the list** | armor | the bird |

- **Hinges**: 14 by 14, open from two sides each. The least a blue target may be.
- **Bird**: 36 by 54, its body 22 wide. From the front and behind it shows through ways of 10 cells (blue passes), from the left and right through three ways of 18 (green passes too).
- **Air**: 16 cells at least between the bird and any post or hinge.
- **What comes off**: a hinge broken takes its three posts: two of the fine side, one of the wide one. That corner is open to every color. All four gone, only the bird is left.

**What turns.** The cage turns by quarters, 4 s apart; then the fine sides are left and right. The bird must not turn with it, or it lies on its side: make it a body of its own (`Piece::body`), that stays upright, or faces the player.

**What is missing in the kit**

- A step that turns by a quarter, at a given time, whatever the player does: `Turn` and `Hide` follow the player. The swing is there (`Move::Swing`).
- **Echo is 9 cells wide, and the wide ways 18: she can fly in.** Something must stop her and not the waves: a floor she cannot enter, inside (0, 0, 102, 94). If not, let it be the trick of the fight, and let the bird peck.
- The wires are **not** in the shape: `o` cells are solid. They are to be drawn as the rails and the halos are (`boss_signs`), under the parts: a frame through the middles of the posts, 3 cells inside the box; a ring of radius 26 round the middle, and a line from each post and hinge to it. As in `target/design/bosses21-shapes.png`. Without them it does not look like a cage: this counts.
- The medal and the bestiary use the shape alone: give them the wires too.

**Changed from the concept**: seen from right above, not from the front: the dome is a ring. Two posts on each wide side instead of one, for ways of 18 as measured in the catalogue; four in front as drawn. No perch.
