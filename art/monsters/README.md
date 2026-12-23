# The monsters

Drawings of bosses and enemies for the game. The user keeps the ten bosses.
In the game: Carcinos, the Bonnacon, Ammout, the Ghost Net, the Eagle, the
Sampo, the Great Ear, Bakunawa, Humbaba and Ullikummi, cut from their `shape.txt`
when the game is built (`crates/sim/src/boss.rs`): a retouch of these files changes the
fights.

![All the monsters](sheet.png)

## Bosses

Two for each pair of levels, for variety.

| Monster | Origin | Levels | Colors, in order | Shoots | In a line |
|---|---|---|---|---|---|
| [Carcinos](boss-carcinos/monster.md) | Greece | 1-2 | blue, green | no | A crab hiding behind its claws |
| [The Bonnacon](boss-bonnacon/monster.md) | Medieval bestiaries | 1-2 | blue, green | blue fireballs | A bull that runs away and shoots behind it |
| [Ammout](boss-ammout/monster.md) | Egypt | 3-4 | green and red evenly, blue | no | The Devourer, who weighs the blows |
| [The Ghost Net](boss-filet-fantome/monster.md) | Contemporary theme | 3-4 | blue, green, red | blue buoys, green bottles | To reach its bag, one must enter its mouth |
| [The Eagle at the End of the Sky](boss-aigle-du-ciel/monster.md) | Norse lands | 5-6 | blue, green, red | a gust that pushes | The eagle of the wind, to be taken from behind or by a bounce |
| [The Sampo](boss-sampo/monster.md) | Finland | 5-6 | all three, in the order one likes | blue salt, green flour, red coins | A mill whose stones only break while they grind |
| [The Great Ear](boss-grande-oreille/monster.md) | Contemporary theme | 7-8 | red, blue, green, then violet | a wave toward the last noise | A listening station that answers the noise of shots |
| [Bakunawa](boss-bakunawa/monster.md) | Philippines | 7-8 | blue, green, red, then violet | blue and green crescents, a wave that pushes | Six moons to make it give back; the seventh serves as an exchanger |
| [Humbaba](boss-houmbaba/monster.md) | Mesopotamia | 9-10 | blue, green, red, violet | a wave all around | Seven radiances to take in order, which become exchangers |
| [Ullikummi](boss-ullikummi/monster.md) | Hittites | 9-10 | red, then violet | blue and green shards, a wave that pushes | A growing giant of stone: break the new before it hardens |

### Shots: a common rule

- A **projectile** is a small colored body (6 to 11 cells) that flies at the
  player: a wave of its color breaks it in flight, or one dodges it. A white
  one does not break. Each boss has its own, drawn in its `concept.svg`,
  never in `shape.txt`.
- A pale **big wave** pushes the ship and does not wound.
- Waves never wound. The cards of the Great Ear and of Humbaba, older, speak
  of a wave without saying what it does: it should push too, or become a
  projectile.

## Enemies

| Monster | Origin | Levels | Size | Colors | In a line |
|---|---|---|---|---|---|
| [Kama-itachi](enemy-kama-itachi/monster.md) | Japan | 1-10 | 11, passes everywhere | blue, or red, or green | Three weasels: one pushes, one cuts, the last one heals |
| [Ahuizotl](enemy-ahuizotl/monster.md) | Aztec Mexico | 3-8 | 15, wide passages | blue, green | Its hand grabs the ship |
| [The Eye of Balor](enemy-oeil-de-balor/monster.md) | Ireland | 4-9 | 30 x 25, fixed | red | Fragile only while it looks |
| [Koschei's egg](enemy-oeuf-de-kochtchei/monster.md) | Russia | 5-10 | 15, wide passages | red, green, blue | Boxes within boxes, a color each |

## Common rules

- White: reflects and never breaks. Light blue: mirror. A bright color:
  breaks to that color. The light lines on the colored parts, in the
  drawings, recall the waves that make them resonate.
- A part closed in by armor is safe. The armor opens or falls in pieces when
  other parts break: that is what makes the stages.
- `o` is a drawn line, with no effect: these cells must not stop the waves.

## In each folder

- `concept.svg` and `concept.png`: the drawing, with the player's ship at the
  same scale;
- `shape.txt` and `shape.png`: the shape in the game's cells;
- `monster.md`: the card.

`python3 art/monsters/render.py` draws the pictures again and checks the
shapes.
