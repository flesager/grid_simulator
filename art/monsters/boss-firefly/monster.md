# The Firefly

![The Firefly](concept.png)

## Idea

Answer her as she asks.

## Inspiration

The Americas: *Photuris*. Checked: J. E. Lloyd, *Science*, 1965: the females answer the flashes of the males of other kinds (*Photinus*), and eat who comes; one female has the answers of at least three kinds; males that flash two or three times in a row exist. **To know for `bosses10.md`**: in nature it is the *males* who flash first and the *females* who answer, so our fight has it the other way round: she asks, Echo answers. A light left to who asks first would be dull: keep it, and let the page say *"she has learned them all"*, not that she calls that way. Their light is yellow green; ours is pale by the rule of the land. **Ours**: four round marks down her back that stay lit as she counts, wings folded small under her cases as her weak points, a shield over her head from under which two eyes look out. A true beetle, six legs, no human face.

## Fight

As in `target/design/bosses10.md`. In short:

- **Aloft, nothing to hit** (`shape`, `shape-lit`): cases held out in front of the wings, her back free: *the count stays lit on it*, one round mark after the other.
- **She dives** (`shape-dives`): narrow, all swept back, her lamp bright.
- **After a dive** she sits with one case lifted (`shape-sits-blue`, `-green`), or both a little (`-red`): the next part alone.
- **Answered**, she comes down and sits *puzzled* (`shape-open`): both cases thrown wide, her lamp drawn in, her feelers crooked. All bare from behind and from the sides, nothing from the front: the cases and the shield are before it.
- *Blue is her left wing in the drawing, folded, green the right one*: broken, that wing is a rag, in flight too.

## Level

78: she asks what the knocking tree has asked since 76, under fire.

## Letters and colors

- `b`, `g` her folded wings, `r` her back between them; `#` edges, eyes, feelers, the lit lamp; `o` her cases, shield, wings, the lamp when it is dark.
- **Without color**, as in the last chapters: blue, thin lines; green, three bars; red, two wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![Lamp dark](shape.png) ![Lamp lit](shape-lit.png) ![Stage 2](shape-green.png) ![Stage 3](shape-red.png) ![She dives](shape-dives.png) ![Shut](shape-sits.png) ![Blue](shape-sits-blue.png) ![Green](shape-sits-green.png) ![Red](shape-sits-red.png) ![Puzzled](shape-open.png) ![Puzzled, stage 3](shape-open-red.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 74 by 73 | (37, 34) | she flies, her lamp dark; stage 1 |
| `shape-green` | 74 by 73 | (37, 34) | stage 2, one wing torn |
| `shape-red` | 74 by 73 | (37, 34) | stage 3, both torn |
| `shape-lit` | 74 by 73 | (37, 34) | the same, her lamp lit |
| `shape-lit-green` | 74 by 73 | (37, 34) | stage 2 |
| `shape-lit-red` | 74 by 73 | (37, 34) | stage 3 |
| `shape-dives` | 74 by 73 | (37, 34) | she dives, her lamp bright |
| `shape-dives-green` | 74 by 73 | (37, 34) | stage 2 |
| `shape-dives-red` | 74 by 73 | (37, 34) | stage 3 |
| `shape-sits` | 74 by 73 | (37, 34) | down, her cases shut; nothing to hit. As she lands, as she looks about, before she flies off |
| `shape-sits-blue` | 74 by 73 | (37, 34) | after a dive: one case lifted. `b` (14, 17, 35, 37), 21 by 20: behind 67 %, front left 41 %, left 90 %, behind left 87 % |
| `shape-sits-green` | 74 by 73 | (37, 34) | after a dive: the other. `g` (40, 16, 61, 38), 21 by 22: behind 67 %, behind right 88 %, right 95 %, front right 42 % |
| `shape-sits-red` | 74 by 73 | (37, 34) | after a dive: both a little. `r` (22, 9, 52, 37), 30 by 28: behind 60 %, behind right 63 %, right 75 %, left 75 %, behind left 67 % |
| `shape-open` | 74 by 73 | (37, 34) | answered, puzzled: all bare. `r` (22, 10, 52, 37), 30 by 27: behind 60 %, behind right 57 %, right 37 %, left 48 %, behind left 57 %. `g` (41, 21, 66, 42), 25 by 21: behind 56 %, behind right 100 %, right 95 %, front right 38 %. `b` (10, 23, 30, 41), 20 by 18: behind 60 %, front left 35 %, left 94 %, behind left 95 % |
| `shape-open-green` | 74 by 73 | (37, 34) | stage 2. `r` (22, 10, 52, 37), 30 by 27: behind 60 %, behind right 57 %, right 37 %, front left 25 %, left 56 %, behind left 59 %. `g` (41, 21, 66, 42), 25 by 21: behind 56 %, behind right 100 %, right 95 %, front right 38 % |
| `shape-open-red` | 74 by 73 | (37, 34) | stage 3. `r` (22, 10, 52, 34), 30 by 24: behind 60 %, behind right 63 %, right 58 %, front right 26 %, front left 26 %, left 62 %, behind left 59 % |
| `shape-mark` | 6 by 6 | (3, 3) | one mark, lit |

## Joints and centers

- One body; its point is the middle of her back.
- **The four marks**, their middles from the point, first to last: (0, 5), (0, -1), (0, -8), (0, -14). In the files they are small dark rounds; lay `shape-mark` on as many as she has counted. While she dives the first one is close to her cases, all four are free.
- Her lamp: 25 cells behind the point, 17 across.

## To integrate it

- It has: stalks, dashes, rings, aims and lands.
- It lacks: the knock, for a boss.
- **Her lamp is out whenever something is bare**: in all `sits` and `open` files it is dark and drawn in. Keep the disc of light, and the small lights of the wall, 20 cells away from her then.
- *No light over the screen*: `shape-lit` for 0.35 s, a pale disc of radius 24 at a sixth of its strength round the lamp, no more.
- 74 by 73 with cases and feelers (64 by 46 said the text); sitting, her body alone is 32 by 60. The circle of 44 of her landing covers her body, not the tips of her cases.
- The marks go out all together after 5 s, and those of the first signal at the second one (stage 3).
- She lands facing the player who steps aside: she does not turn while she is puzzled, so one goes round her.
