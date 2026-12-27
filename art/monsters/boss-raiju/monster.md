# The Raiju

![The Raiju](concept.png)

## Idea

It comes down where you call it.

## Inspiration

Japan, the Edo time: the thunder beast, asleep in fair weather, wild in storms, that comes down with the lightning and leaves its claws in the bark (split trees were "scratched by the raiju"). Checked: a badger, a weasel or a cat according to the teller, some 60 cm long; webbed feet and claws that curve inward (*Sunkoku Zasshi*); fur of a glossy grey (*Echigo Nayose*); **two legs before, four behind, a tail split in two** (Takizawa Bakin, *Gendo Hogen*). Ours keeps those last lines, which no modern raiju known to us does; the bands of the head are a badger's, and the masked palm civet's, the animal it may have been. Beasts said to be raiju were shown at fairs, and proved to be badgers: *not a god, and nobody's cult*. To correct in `bosses8.md`: some texts call it the companion of the kami Raijin; he stays out, no drums, no god's sign.

## Fight

As in `target/design/bosses8.md`. In short:

- **Weak points**, one after the other in the same place: its back, **green**; under it, **blue**; then its belly, **red**.
- *On a rod its two tails swing aside*: straight behind it, away from the rod, there is nothing before what is bare. From the sides, legs and tails cover it.
- In a leap its coat is shut: a line along the spine tells the color, no more.

## Letters and colors

- `g`, `b`, `r` the weak part of the stage; `#` coat, tails, claws; `o` the bands of its head, eyes' ground, rings of the tails, lines between limbs..
- **Without color**, as in all this chapter: blue, thin lines; green, three bars; red, two wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side.

![In a leap](shape.png) ![Stuck](shape-stuck.png) ![Blue](shape-stuck-blue.png) ![Its belly](shape-stuck-red.png) ![It climbs](shape-climbs.png) ![In the cloud](shape-glow.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 54 by 74 | (27, 40) | in a leap, green to come. `g` only a line, (25, 27, 30, 46) |
| `shape-blue` | 54 by 74 | (27, 40) | in a leap, blue |
| `shape-red` | 54 by 74 | (27, 40) | in a leap, red |
| `shape-stuck` | 54 by 74 | (27, 40) | claws in a rod. `g` (17, 19, 37, 43), 20 by 24: from behind 85 %, else 0 |
| `shape-stuck-blue` | 54 by 74 | (27, 40) | `b` (18, 23, 36, 43), 18 by 20: behind 67 % |
| `shape-stuck-red` | 54 by 74 | (27, 40) | `r` (16, 16, 39, 44), 23 by 28: behind 87 % |
| `shape-climbs` | 54 by 74 | (27, 40) | gathered, one paw over the other. `g` (17, 22, 37, 46): behind 80 %, sides 12 % |
| `shape-climbs-blue` | 54 by 74 | (27, 40) | `b` (18, 26, 36, 46): behind 78 % |
| `shape-climbs-red` | 54 by 74 | (27, 40) | `r` (15, 19, 39, 47): behind 100 %, sides 21 % |
| `shape-glow` | 36 by 35 | (19, 17) | in the cloud: two eyes and sparks. A light, not a body: in nine pieces and two eyes, not to be loaded as cells |

## Joints and centers

- One body, one point: the middle of its back.
- **The rod is in front of it**: the middle of the rod 34 cells from the point, straight ahead (downward in the files). To land: turn it so that its front looks at the rod and its behind at the outside, the point 34 cells out from the rod.
- To climb: from `shape-stuck` to `shape-climbs`, then the point slides to the rod in 1 s and it fades up into its glow.

## To integrate it

- It has: `masts.rs` (leaps to a mast), gallop, fans.
- It lacks: being in the cloud (the glow, drawn as a light, as embers or eyes are) and falling where it is called. A shadow on the ground where it will land.
- 54 by 74 with tails and claws, in place of 70 by 34; its body alone is 34 wide.
