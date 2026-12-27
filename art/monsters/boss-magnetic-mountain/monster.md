# The Magnetic Mountain

![The Magnetic Mountain](concept.png)

## Idea

Two halves of a black mountain, that draw each other. Stand between them, then leave.

## Inspiration

Two old things that are often mixed. On his map of 1569, Mercator puts at the pole a great black rock, *Rupes Nigra et Altissima*, **but gives it no magnetic power**: the magnetic pole is another rock, drawn apart, north of the Strait of Anian. The mountain that draws the nails out of ships is much older, and of warm seas: Pliny and Ptolemy speak of it, and the *Thousand and One Nights* (the third kalandar). `bosses6.md` made one of the two: **ours joins them on purpose**. Ours too: the rock broken in two halves that fit, the nails that run from its back to the seam.

## Fight

As in `target/design/bosses6.md`. In short:

- **Weak points**, only while they are stuck: a vein behind each half, **blue** on one, **red** on the other; then the lodes on both sides of the seam, **green**, two on each half.
- **Without its colors**: the half with the tooth is the blue one, the half with the hollow the red one.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side.

![The blue half](shape.png) ![Stuck](shape-stuck.png) ![The red half](shape-red.png) ![Stuck](shape-red-stuck.png)

Each half is a body. Its front, downward, is the seam: it always looks at the other half.

| | Letter | blue half, 66 by 53 | stuck, 64 by 50 | red half, 65 by 46 | stuck, 64 by 42 |
|---|---|---|---|---|---|
| rock | `#` | all the rest | | | |
| left lode | `g` | (4, 24, 24, 45) | (3, 21, 23, 42) | (4, 25, 24, 46) | (3, 21, 23, 42) |
| vein | `b`, `r` | (19, 3, 47, 23), 28 by 20 | (18, 0, 46, 20) | (16, 4, 51, 26), 35 by 22 | (15, 0, 50, 22) |
| right lode | `g` | (42, 24, 62, 45) | (41, 21, 61, 42) | (42, 25, 62, 46) | (41, 21, 61, 42) |

Same names, same order in the four files (rock, left lode, vein, right lode). To cut the lodes apart: (0, 0, 33, 60), then all.

- **Point**, the middle of the seam: (33, 45), (32, 42), (33, 46), (32, 42). **Stuck**: both points on the same place, one half turned right round: the tooth of the blue one, 8 cells, fills the hollow of the red one. Together 64 by 84.
- **Open**: apart, nails stand all round the back, the veins are half shut in, and nothing is bare by rule. Stuck, a vein is wholly open behind, the lodes on their outer side (81 %); in front they face each other, shut.
- **The rock is black**: made of `o`, dark cells that are solid, inside a white edge. The edge must stay, or it is lost on the dark ground. A white rim round each colored part keeps the dark cells of the rock out of it.
- **Its points of nails**: on the ground, dashed lines from one half to the other when they line up, as in the concept: drawn by the code.
