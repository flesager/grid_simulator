# What embodies the player

Three proposals. The user chose Echo, which is in the game
(`crates/game/src/echo.rs`).

![The three proposals](sheet.png)

| Proposal | What it is | The two cannons | The hull (5 points) | In a line |
|---|---|---|---|---|
| [Echo](echo/player.md) | A voice with two heads (Greek myth) | Two mouths: a small blue one, a big red one | Five beads of the tail | **Chosen**: the two mouths, and the most character |
| [The Tree Frog](rainette/player.md) | A small white frog | Two vocal sacs, a small one and a big one, that swell | Five spots on its back | The easiest to read: a full sac is a ready cannon |
| [The Cicada](cigale/player.md) | An insect that sings with its flanks (Greek myth) | Two membranes under the wings | Five bands of its belly | The clearest direction, and a fine death: it leaves its shed skin |

## In the game

Over real waves of the game, at its real size (3 pixels a cell), in eight
directions. From top to bottom: the ship as it was, Echo, the Tree Frog, the
Cicada; then the same at 80%.

![The proposals over the game's waves](in-game.png)

## Common rules

- Nearly white, with a dark outline: readable over any wave. Blue on the
  left, red on the right.
- The red side is always larger than the blue one, for Echo and the Tree
  Frog: long wide waves on one side, short precise ones on the other.
- The color empties at a shot and comes back with the reload.
- The hull is read on the body: five signs, one less at each hit.

## In each folder

- `concept.svg` and `concept.png`: the drawing and its states;
- `shape.txt` and `shape.png`: a reduction in 13 by 13 cells, to compare;
- `player.md`: the card.

`echo/small.svg` is Echo as put into the other drawings, by `render.py`.

`python3 art/monsters/render.py` draws the pictures again, but for
`in-game.png`.
