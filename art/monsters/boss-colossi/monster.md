# The Colossi of Memnon

![The Colossi of Memnon](concept.png)

## Idea

Color the song of one, and it breaks the other.

## Inspiration

Thebes, in Egypt: two seated giants of stone. They are **King Amenhotep III**, twice, before his temple; the Greeks took them for Memnon, son of the Dawn. An earthquake, in 27 before our era, broke the northern one; after that it was heard at dawn, like the string of a lyre that snaps (Strabo, then Pausanias), and the Greeks said that he greeted his mother. It fell silent when it was mended, by tradition under Septimius Severus. `bosses7.md` is right; to add: **only the broken one sang**. So the cold one, the broken one, should sing first. **Ours**: that both sing, seals, crossed hands. A king of old, a stone; no god, no sign of worship.

## Fight

As in `target/design/bosses7.md`. In short:

- **Weak points**: the hot one's seal, **red**; the cold one's, **blue**; under each, a crack, **green**. Open in front, between the knees.
- **Without their colors**: the hot seal has three wide bars, the cold one thin lines; the crack is a star of splinters. And the cold one has a broken head, no striped cloth, a throne gnawed by time.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it, turn it round it. It is written in each file as well. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side, dark cells of the shell counted as solid.

**Dark shells**: made of `o`, solid dark cells, inside a white edge, `#`, as the Magnetic Mountain is. The edge must stay whole: it is what one sees on dark ground, the dark is what one sees on pale sand; and it keeps the dark cells from being taken for a colored part.

![Hot, crossed](shape.png) ![Hot, apart](shape-apart.png) ![Cold, crossed](shape-cold.png) ![Cold, apart](shape-cold-apart.png) ![Hot, cracked](shape-crack.png) ![Cold, cracked](shape-cold-crack.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 108 by 85 | (54, 43) | hot, hands crossed: a corner of the seal shows, nothing reaches it |
| `shape-apart` | 110 by 85 | (55, 43) | hot, hands on its knees. `r` (40, 51, 70, 75), 30 by 24: front 100 % |
| `shape-crack-crossed` | 108 by 85 | (54, 43) | hot, seal gone, hands crossed |
| `shape-crack` | 110 by 85 | (55, 43) | hot, hands apart. `g` (42, 50, 68, 76), 26 by 26: front 100 % |
| `shape-cold` | 108 by 85 | (54, 43) | cold, hands crossed |
| `shape-cold-apart` | 110 by 85 | (55, 43) | `b` (43, 53, 67, 73), 24 by 20: front 100 % |
| `shape-cold-crack-crossed` | 108 by 85 | (54, 43) |  |
| `shape-cold-crack` | 110 by 85 | (55, 43) | `g`, as the other |

- **Two bodies, each in its own files.** They face each other: the cold one turned right round.
- **The mouth**, 12 wide: 6 cells behind the point (between 7 and 3): the song starts there.
- **Under crossed hands** the seal is in the file only by the corner one sees: count the song's 2 s apart, as the rules say, not on its cells.
