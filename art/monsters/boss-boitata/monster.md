# The Boitatá

![The Boitatá](concept.png)

## Idea

What it gives back lights the trees, and the trees are in its way.

## Inspiration

Brazil. Checked: Jose de Anchieta, in his letter from Sao Vicente of the end of May 1560, writes *baetata*, "which means a thing of fire", among the spirits people feared by the sea and the rivers, a light that darts about; *not a snake yet*: *mbae* is thing, *mboi* is snake, and the words were later taken for each other. The snake is in J. Simoes Lopes Neto, *Lendas do Sul*, Pelotas, 1913 (he died in 1916: public domain; read there): **a night that would not end, and a flood; the great snake comes out of its hole and eats only the *eyes* of the dead beasts, each of which kept a spark of the last sun; it turns transparent with all the small lights in it; it dies, for light does not feed, the light gets loose, and the sun comes up again**. That is our end, nearly word for word. It guards the fields from those who burn them in other tellings. **To know for `bosses10.md`**: ours swallows lamps, not eyes, *and nobody should add the eyes*. **Is it revered?** I looked, in Portuguese and English, at Guarani and Tupi peoples of today, at umbanda, candomble, jurema, encantaria: it is told as folklore, taught in schools, given to a journal of oral literature as its name; *no cult and no prayer to it found*. My sources were general, not the ethnography of each people. **So the name stays**; if somebody of there says otherwise, *the Lamp Eater*, same body. **Ours**: a broad, blunt water snake of dark glass, a lamp in each ring, the small ones it ate shining through its brow, eyes like two lamps ("like two lighthouses", it is told). No flames, no horns, no bull.

## Fight

As in `target/design/bosses10.md`. In short:

- **A ring** says its color before it is bare, by pale lines beside its lamp: five, three, two wide. *Bare*, the color goes over its whole width: open from both sides, the next rings shut the rest. *Empty*, it is slack and dark, a hole where the lamp was; then the chain closes up without it.
- **Order**, from the head: red, red, green, green, blue, blue, the tail. From the tail up, as the text has it.
- **It dashes** with its mouth shut (`shape`). It ran into a lit tree: `shape-stunned`, all rings bare.
- **It spits**: `shape-spits`, lights in its throat, nothing to hit.
- **Stage 3, the head alone**: `shape-open` as it goes for a lamp and swallows, `shape-stunned-open` against a tree: the throat, green, *in front*.
- **The end**: `shape-asleep`, round Echo's feet.

## Level

80, the end of the wood, large.

## Letters and colors

- `b`, `g`, `r` rings; `g` the throat; `#` edges, eyes, lamps, signs; `o` glass.
- **Without color**, as in the last chapters: blue, thin lines; green, three bars; red, two wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![Its head](shape.png) ![It spits](shape-spits.png) ![Its throat](shape-open.png) ![Stunned](shape-stunned.png) ![Stunned, the throat bare](shape-stunned-open.png) ![Blue, shut](shape-ring-blue.png) ![Blue, bare](shape-ring-blue-bare.png) ![Blue, empty](shape-ring-blue-empty.png) ![Green, shut](shape-ring-green.png) ![Green, bare](shape-ring-green-bare.png) ![Red, shut](shape-ring-red.png) ![Red, bare](shape-ring-red-bare.png) ![Its tail](shape-tail.png) ![Asleep](shape-asleep.png) ![A lamp](shape-lamp.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 54 by 50 | (27, 24) | the head, mouth shut |
| `shape-spits` | 54 by 50 | (27, 24) | mouth open, sparks in it; nothing to hit |
| `shape-open` | 54 by 50 | (27, 24) | mouth open, the throat bare. `g` (13, 26, 41, 49), 28 by 23: front right 52 %, front 79 %, front left 54 % |
| `shape-stunned` | 54 by 50 | (27, 24) | stunned, mouth shut; nothing to hit on it |
| `shape-stunned-open` | 54 by 50 | (27, 24) | stunned, the throat bare. `g` (13, 26, 41, 49), 28 by 23: front right 52 %, front 79 %, front left 54 % |
| `shape-ring-blue` | 38 by 36 | (19, 18) | a blue ring, lit, shut |
| `shape-ring-blue-bare` | 38 by 36 | (19, 18) | the same, bare. `b` (0, 6, 38, 30), 38 by 24: behind right 29 %, right 62 %, front right 31 %, front left 31 %, left 58 %, behind left 31 % |
| `shape-ring-blue-empty` | 38 by 36 | (19, 18) | the same, its lamp gone |
| `shape-ring-green` | 38 by 36 | (19, 18) | a green ring, lit, shut |
| `shape-ring-green-bare` | 38 by 36 | (19, 18) | bare. `g` (0, 6, 38, 31), 38 by 25: behind right 33 %, right 72 %, front right 36 %, front left 36 %, left 68 %, behind left 33 % |
| `shape-ring-green-empty` | 38 by 36 | (19, 18) | its lamp gone |
| `shape-ring-red` | 38 by 36 | (19, 18) | a red ring, lit, shut |
| `shape-ring-red-bare` | 38 by 36 | (19, 18) | bare. `r` (0, 5, 38, 32), 38 by 27: behind right 38 %, right 74 %, front right 38 %, front left 40 %, left 74 %, behind left 36 % |
| `shape-ring-red-empty` | 38 by 36 | (19, 18) | its lamp gone |
| `shape-tail` | 24 by 28 | (12, 15) | the tail, trailing upward |
| `shape-asleep` | 44 by 42 | (22, 20) | after the fight, small and pale; drawn only |
| `shape-lamp` | 12 by 16 | (6, 10) | a lamp it gave back, lit; the one of the rooms will do as well |
| `shape-lamp-out` | 12 by 16 | (6, 10) | the same, out |
| `shape-spark` | 6 by 8 | (3, 4) | a spark |

## Joints and centers

- **The chain**: from the head's point to the first ring's 27, from ring to ring 27, from the last one to the tail 24: 224 long in all with its six rings. Each link over the one behind it, the head on top.
- Each link along its way, front downward.
- `asleep`: its point is in the middle, where Echo stands; 14 cells are free across.
- A dropped lamp: at the ring's point.
- Sparks leave 18 in front of the head's point.

## To integrate it

- It has: a chain that follows its head, dash, stunned by what stands, fans, flees.
- It lacks: lamps that fall, stay and are carried; the dark before its head; going for a lamp.
- Head 54 by 50 (52 by 46 said the text); rings 34 by 34, 38 wide with their color, that sticks out 2 on each side *so that something reaches it*; tail 24 by 28.
- **A bend shuts its inner side**: on a turn of radius under 60 neighbors cover some of the color. Stunned, let the chain straighten, or go by the outside.
- *A lamp on the ground within 20 cells of a bare ring*: hold the lamp's halo back while the ring is bare, or drop it at the outside of the curve. In a bare ring no lamp is drawn, on purpose: the color is the lamp seen through the glass.
- `empty` is filled and thin-edged: it is no hollow outline, that stays with the late ones of the fair.
- The accents, *Boitatá*, are right in Portuguese; the folder has none.
- The lamps that come back behind the walls: small pale dots, no more.
