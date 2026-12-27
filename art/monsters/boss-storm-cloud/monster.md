# The Storm Cloud

![The Storm Cloud](concept.png)

## Idea

Only its own lightning hurts it, sung by a horn.

## Inspiration

The weather. A heap of folds with rags blown off it on one side, from clouds as they are, seen from above; the marks in its lights are the *tree* that a spark burns into resin or wood (Lichtenberg's figures, 1777, from memory). The eye is that of a cyclone: calm in the middle, the worst in the wall round it. **Ours**: the lights in tears, the song from below. No face, no god of thunder, no drum, no hammer, no emblem: the zigzag of a first drawing was taken out, too near several badges. Unlike Charybdis and the Simoom, which are whirls with arms, *it does not turn* before its last stage.

## Fight

As in `target/design/bosses8.md`. In short:

- **Weak points**: its lights, **yellow**, which only a horn hurts; then its heart, **green**, in the eye.
- **How far one is**: its lights (three, two, one) and its size, which goes down with them (172, 145, 114 across, rags counted). Half a light gone: a rag of yellow in a tear too large for it.
- Last stage: `shape-eye` round the ship, the room dark beyond, `shape-heart` in the clear.

## Letters and colors

- `y` the lights; `g` the heart; `#` the edges of folds, of tears; `o` folds.
- **`y` is new in a boss's shape**: `color_of` in `drawing.rs` does not know it (nor does `art/monsters/render.py`, where it would be `(255, 205, 40)`, the yellow of `colors.rs`). It is a letter of the rooms already (`path_gen/drawn/drawing.rs`).
- **Without color**: yellow, *a forked tree*, dark on light; green, three bars, on a ragged heart. **With the color-blind palette** this wavelength, 51, is a dull salmon, (207, 130, 110), not far from the orange that stands for red (and what is *called* yellow there is violet): only the tree, the ragged tear and the dark body tell it. Red does nothing to it, and shows it.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 50.

![Three](shape.png) ![Half gone](shape-half.png) ![Two](shape-two.png) ![One and a half](shape-two-half.png) ![One](shape-one.png) ![The eye](shape-eye.png) ![Its heart](shape-heart.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 172 by 104 | (95, 54) | three lights: `y` round (100, 40), (59, 58) and (130, 68), some 28 across |
| `shape-half` | 172 by 104 | (95, 54) | one of the three half gone (the left one) |
| `shape-two` | 172 by 104 | (95, 54) | two lights, smaller |
| `shape-two-half` | 172 by 104 | (95, 54) | one of the two half gone |
| `shape-one` | 172 by 104 | (95, 54) | one light, smaller still, right in the middle |
| `shape-eye` | 118 by 121 | (59, 60) | the wall of the eye: a ring, 118 across, 61 clear in the middle |
| `shape-heart` | 23 by 22 | (11, 11) | `g`, all of it, 23 by 22: open on all sides |

## Joints and centers

- One body that flies and does not turn; its point is its middle, the same in the five files. The lights are at (5, -14), (-36, 4), (35, 14) from it; with two left, (21, -5) and (-24, 7); with one, at the point.
- **The eye** turns round its point, slowly, against the way its rags point (clockwise on the screen); the heart hangs in it, held by nothing.
- A song hits what is over the horn: aim it at the light nearest to the horn, and that is the one to make half.

## To integrate it

- It has: stalk aloft, strikes, winds, the haze of Charybdis.
- It lacks: the letter `y`; a flying body that a horn can hurt; going after steam; a dark room with a clear eye.
- **From four songs to five drawings**: three, two and a half, two, one and a half, one, and the fourth song opens the eye (`shape-one` breaks up).
- It must lie *over* ship and room without hiding them: half clear, edges full, or only its edges and lights when the ship is below it.
- 172 by 104 with its rags, 150 by 100 without.
