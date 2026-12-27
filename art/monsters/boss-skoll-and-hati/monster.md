# Skoll and Hati

![Skoll and Hati](concept.png)

## Idea

Heat and cold on four legs. The water is your third cannon.

## Inspiration

Norse: Snorri's *Edda* (*Gylfaginning*) says it plainly: Skoll runs after the sun, Hati, the son of Hrodvitnir, before her: he wants the moon. The older poem (*Grimnismal* 39) names the same two, both about the sun, and says nothing of the moon. So "one after the sun, the other after the moon" is **right, by Snorri**. Ours: that the one is hot and the other cold, the pelts, the signs on them, the heart under the pelt, and that they fall through ice. No wolf of a game or film is meant: no armor, no scars, no blue glow in the eyes.

## Fight

As in `target/design/bosses6.md`. In short:

- **Weak points**: the pelt, then the heart: **red** for Skoll, **blue** for Hati.
- **Without their colors**: a sun on one, a moon on the other. The signs must stay readable: it is all that tells them apart.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side.

![Hati](shape.png) ![Skoll](shape-sun.png) ![The heart](shape-heart.png) ![In the water](shape-water.png)

One wolf for both: read `b` as `r` for Skoll. Only the sign on the pelt differs: `shape-sun.txt` is Skoll's first pose, cell for cell the same but for the sign.

| | Letter | with its pelt, 36 by 67 | heart bare, `-heart`, 36 by 67 | in the water, `-water`, 36 by 52 | Role |
|---|---|---|---|---|---|
| body | `#` | all the rest | all the rest | all the rest, no hind legs, no tail | armor |
| pelt | `b` | (2, 8, 34, 40), 32 by 31: sides 71 %, behind 25 %, front 0 | | | limb |
| heart | `b` | | (5, 12, 31, 37), 26 by 24: sides 54 %, behind 8 % | (5, 0, 31, 25): behind 100 %, sides 71 % | core |

Same order (body, then the colored part). **Pelt and heart are two parts, never in the same file**: the pose changes when the pelt is gone. If it falls in with its pelt on, it is the heart that shows: `-water` serves both, as the rules say ("heart bare, whatever is left of the pelt").

- **Point**, on the back between the shoulders: (18, 36), (18, 36), (18, 21).
- **Smaller than asked** (64 by 34): 67 by 36, near enough.
- **From behind**, tail and hind paws hide most: the side is the place. In the water, behind is wide open.
- **A ring of dark water, 24 of radius, with a pale rim**, round the wolf that fell in: drawn by the code, as in the concept.
