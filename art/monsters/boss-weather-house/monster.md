# The Weather House

![The Weather House](concept.png)

## Idea

What hurts one of them sends that one back in: step aside.

## Inspiration

The toy: a chalet, a strip of twisted gut, a man and a woman on one beam. Gut slackens in damp air and tightens in dry, and that turns the beam: he comes out for rain, she for sun, as in `bosses8.md`. Checked: the first text is **Jacob Leupold's *Theatrum aerostaticum*, Leipzig, 1726**, on one he had built years before; in 1735 Zedler's lexicon says they are sold at markets everywhere. So *the beginning of the 18th century, or the end of the 17th*, and **German before it is Alpine**: the chalet is the later fashion. Roof of shingles held by stones, whitewash, fretwork, from old farmhouses. **Ours**: two people who only ever look at the sky, a cuckoo that is sorry; no copy of a maker's model.

## Fight

As in `target/design/bosses8.md`. In short:

- **Weak points**: his coat, **red**; her dress, **blue**.
- Out, bare: umbrella or parasol open behind the head, coat or dress before. In, sheltered: arms crossed, umbrella or parasol folded, only a bit of color at the collar and below.
- Before he goes in he looks up: his eyes are high in his face already. A step of one cell back and forth is enough.

## Letters and colors

- `r` his coat, `b` her dress; `#` faces, hands, parasol, whitewash, stones, edges; `o` umbrella, hat, hair, shingles, eyes. The two doors are **empty** (`.`).
- **Without color**, as in all this chapter: blue, thin lines; green, three bars; red, two wide bars. He is square and dark behind, she a bell on a pale fan.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 50.

![The house](shape.png) ![He, out](shape-he.png) ![He, in](shape-he-in.png) ![She, out](shape-she.png) ![She, in](shape-she-in.png) ![The beam](shape-arm.png) ![The cuckoo](shape-cuckoo.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 168 by 62 | (84, 31) | the house. Doors: 34 wide, from x 7 to 41 and 127 to 161, open in front; nothing to hit |
| `shape-he` | 36 by 40 | (18, 23) | out. `r`, 26 by 22 |
| `shape-he-in` | 36 by 40 | (18, 23) | in. Two bits of `r`, not to be hit |
| `shape-she` | 30 by 37 | (15, 21) | out. `b`, 20 by 17 |
| `shape-she-in` | 30 by 37 | (15, 21) | in. Two bits of `b`, not to be hit |
| `shape-arm` | 6 by 40 | (3, 20) | the end of the beam, 40 long; laid under the one who is out, its front end at his feet |
| `shape-cuckoo` | 26 by 31 | (13, 15) | flies along the wall, beak ahead; nothing to hit |

## Joints and centers

- Planted; the point of the house is its middle, 84 from the left, 31 from the top.
- **Doors**: 60 to the left and to the right of that point. *In*: the point of the figure 14 cells in front of the point of the house. *Out*: 40 in front, so 26 farther (24 asked): the beam slides 26 cells.
- He is behind the **left** door, she behind the **right** one, seen as in the files.
- The hatch of the cuckoo: 15 cells behind the point, in the middle. It flies out over the roof, to one end of the wall, and turns.

## To integrate it

- It has: planted, fans, lanes, runs for the cuckoo (one that is sorry).
- It lacks: two on a beam, that ask how wet a yard is. The strip of gut on the front, a dial, can turn slowly as the yard gets wet: it tells what is coming.
- 168 by 62 in place of 150 by 60: two doors 120 apart and wide enough for him.
