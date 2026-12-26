# The Sea Urchin

![The Sea Urchin](concept.png)

## Idea

All spines, which reflect. Once it has shot them, it is bare until they grow.

## Inspiration

An animal. True to it: the five double rows of holes, the knobs the spines sit on, the mouth with its five teeth, which naturalists call Aristotle's lantern. Ours: it lies on its back, mouth up; and it shoots.

## Fight

- **Movement**: it rolls onto the player, or ahead of them.
- **Shots**: a sector of spines at a time, white, that bounce once off the walls; the side toward the player first.
- **Weak points**: its shell, **green**, where the spines are gone; then its mouth, **blue**.
- **Stages**: 1, it shoots one side: go to that side. 2, it shoots all round, and is bare all over for 3 s. 3, the shell broken, only the mouth is left, that opens and shuts.
- **What the player must understand**: after the spines comes your turn.

## To integrate it

- **Spines**: rings of white, that vanish by sectors and grow back: twelve sectors of 30 degrees.
- The blue mouth is in the middle of the green shell, out of reach until it breaks.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them.

![In the game's cells](shape.png)

`shape.txt`: **106 by 106** cells, exactly symmetrical from left to right. Cut by the game's own `drawing.rs`, in a private copy: it loads, facing the four ways and turned.

| Piece | Letter | Within | Role | Falls with |
|---|---|---|---|---|
| shell | `g` | (23, 23, 83, 83) | limb | |
| mouth | `b` | (42, 42, 64, 64) | core | |
| spines, **twelve parts** | `#` | all, `.apart()` | armor | the shell |

- **Twelve tufts of spines**, one every 30 degrees, on the same rule: they touch the shell and not one another, so `.apart()` makes each a part. All have the same name, and come in the order of the drawing, by columns: to know which is which, take the angle of its middle from the middle of the box, (53, 53).
- **Shell**: 60 across. Shut in by the tufts (3 % open all round). Each tuft away opens an arc of 16 cells: too little for green (20); two side by side open 31, three 42.
- **Mouth**: 20 across, 22 with its dark rim. Only bare once the shell is gone, and then from everywhere. Nothing else is left of it: it must still move and bite.
- The teeth are drawn lines, not white cells: white, they would have hidden half of the blue.

**What moves and turns.** All of it turns round its middle as it rolls: a turn for each 333 cells of way, on the tips of its spines; for each 188 once they are gone. The five sides of its shell show that it turns.

**What is missing in the kit**

- **Parts that go and come back**: a tuft shot is gone, then grows again after so long. They must not come back over Echo: warn, or push her.
- A step that shoots tufts by their side: those nearest to the player, or all of them. Which are gone is where it is bare.
- **White shots**: `Shot` has a color of the three. Here a spine: white, no wave breaks it, it bounces once. To be drawn as a triangle 19 long and 6 wide, its point forward; three for each tuft, as in `target/design/bosses21-shapes-2.png`; radius 3.
- Rolling: `Prowl` keeps its distance; this comes straight on, to where the player will be.

**Changed from the concept**: 9 % smaller; tufts of three spines on a foot instead of spines set at random; fewer knobs.
