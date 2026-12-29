# The Huldra

![The Huldra](concept.png)

## Idea

Hush, go through her, call her.

## Inspiration

Scandinavia: the *huldra* of Norway, the *skogsra* of Sweden, a woman of the woods with a secret behind. Checked, and **to make exact in `bosses10.md`**: the back hollow as a rotten trunk is told above all in the *south of Sweden* (Gotaland), the tail, a cow's or a fox's, in *central Sweden and Norway*; to have both is to mix two countries, as many do. The hidden people do have herds, fat and pale; of the *vittra* of the north of Sweden one hears the bells and sees no cow: *that is our herd*. She is kind to who treats her with respect, and watched the kilns while the charcoal burners slept (a link to the cold kiln of 74). **Not found**: that one tells her "your petticoat shows"; keep it as our joke, not as folklore. **Ours**: *a tree in an apron*: her head a piece of birch broken off above, two knots with eyes in them and no other face, roots for hair, an apron of birch bark. No skin, no shape of a body, nothing on looks; no modern huldra was looked at.

## Fight

As in `target/design/bosses10.md`. In short:

- **She faces you** (`shape`): an apron, her hair down her back; nothing to hit.
- **Quiet for 2 s**: `shape-gone`, two eyes and the end of a tail. Once one is behind her, `shape-gone-back`: the same, her back in dashes.
- **Called from behind**: `shape-back`, a black hollow up her whole length. *The parts lie one behind the other*: blue at the rim, green, and at the bottom the ember. Each one broken bares the next, in the same opening.
- `shape-covered`, she draws her shawl over it; then she turns.
- **After the herd** she curtsies (`shape-curtsies`), sideways: the next part alone, on her flank.
- Her tail lifts, her twigs, her call: each has its pose.

## Level

72: she tries out the land's rule, what is not called is not there.

## Letters and colors

- `b`, `g`, `r` what is in the hollow; `#` edges, birch, eyes, twigs; `o` bark, roots, shawl. The hollow itself is *empty*, `.`: waves go in.
- **Without color**, as in the last chapters: blue, thin lines; green, three bars; red, two wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![She faces you](shape.png) ![She calls](shape-calls.png) ![Her tail](shape-tail.png) ![Twigs](shape-twigs.png) ![Her back](shape-back.png) ![Stage 2](shape-back-green.png) ![The ember](shape-back-red.png) ![Covered](shape-covered.png) ![She curtsies](shape-curtsies.png) ![Not there](shape-gone.png) ![Not there, from behind](shape-gone-back.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 98 by 65 | (51, 33) | she faces you, walking |
| `shape-calls` | 98 by 65 | (51, 33) | she calls her herd, twigs at her mouth |
| `shape-tail` | 98 by 65 | (51, 33) | her tail lifts, on the left of the drawing; mirror it for the right |
| `shape-twigs` | 98 by 65 | (51, 33) | five birch twigs in her hand |
| `shape-back` | 98 by 65 | (51, 33) | she looks away, her back bare. The green and the red are behind the blue. `b` (42, 1, 60, 18), 18 by 17: behind 100 %, behind right 90 %, behind left 86 %. `g` (41, 18, 61, 35), 20 by 17: under what is before it, 10 % at most. `r` (37, 30, 66, 46), 29 by 16: behind 24 % |
| `shape-back-green` | 98 by 65 | (51, 33) | the blue is gone. The red is behind the green. `g` (41, 14, 61, 35), 20 by 21: behind 100 %, behind right 46 %, behind left 43 %. `r` (37, 30, 66, 46), 29 by 16: behind 24 % |
| `shape-back-red` | 98 by 65 | (51, 33) | only the ember. `r` (37, 29, 66, 46), 29 by 17: behind 93 % |
| `shape-covered` | 98 by 65 | (51, 33) | her shawl over it; nothing to hit |
| `shape-curtsies` | 98 by 65 | (51, 33) | she curtsies, blue on her flank, the right of the drawing. `b` (64, 13, 80, 31), 16 by 18: behind right 68 %, right 94 %, front right 50 % |
| `shape-curtsies-green` | 98 by 65 | (51, 33) | the same, green. `g` (61, 12, 80, 32), 19 by 20: behind right 65 %, right 95 %, front right 43 % |
| `shape-curtsies-red` | 98 by 65 | (51, 33) | the same, the ember. `r` (58, 8, 80, 37), 22 by 29: behind right 77 %, right 86 %, front right 44 % |
| `shape-gone` | 98 by 65 | (51, 33) | **not there**: eyes, end of the tail; drawn only, in three pieces |
| `shape-gone-back` | 98 by 65 | (51, 33) | **not there**, seen from behind: the same, her outline in dashes; drawn only |
| `shape-twig` | 6 by 14 | (3, 8) | a twig that flies, its point to the front |
| `shape-bell` | 10 by 16 | (5, 9) | a cow bell, for the lane of the herd |
| `shape-hoof` | 6 by 6 | (3, 3) | a hoof mark; a sign on the ground |

## Joints and centers

- One body; its point is the middle of it, just behind her head.
- The eyes are at the same place in `shape`, `shape-gone` and `shape-gone-back`: she fades out *round* them.
- The twigs start 33 cells to the right of the point and 6 in front.

## To integrate it

- It has: prowls, lanes, fans, arcs, turns.
- It lacks: there or not from the tick of the last shot; the eyes alone. **`gone` and `gone-back` are drawings, never bodies.**
- Of the box, 98 by 65, her body takes 66 by 63 seen from behind, 58 facing; the rest is her tail, arms and twigs (54 by 60 said the text).
- **The hollow is 31 wide at its bottom and 40 at its rim: it wants a shot from straight behind**, some 15 degrees to each side for the ember. Turned away, she must keep her back on the player for the 4.5 s, or slowly follow, not stand at the angle she had.
- *Curtsy*: turn her so that her right flank looks at the player, or mirror the file for the other flank.
- When she drifts (stage 3), move `shape-gone` with her.
