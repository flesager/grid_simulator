# Ammout, the Devourer

![Ammout, the Devourer](concept.png)

## Idea

A beast with a crocodile's jaws, a lion's mane and a hippopotamus's rump, which weighs the blows it takes. The jaws and the mane must be hurt as much as each other.

## Inspiration

Egyptian myth: at the weighing of the heart, Ammit waits by the scales and devours the hearts heavier than the feather of Maat. The papyri of the *Book of the Dead* (Ani's, for instance) show her as part crocodile, part lion, part hippopotamus. She was feared and had no cult.

Mine: the scales turned into a rule of the fight, the belly behind visible ribs, the beast seen from above. The heart in her belly has the shape of the hieroglyph for the heart, a small jar with two handles.

Well-known modern version: a recent superhero series makes her a standing goddess, with a human body and a crocodile's head. Ours is the four-legged beast of the papyri; nothing is taken from that version.

## Fight

- **Movement**: she walks slowly toward the player, then charges in a straight line, jaws first; she takes time to turn around.
- **Attack**: the charge. After a missed charge into a wall, she stays stunned for two seconds.
- **Weak points**: the jaws, **green**; the mane, **red**; then the belly, **blue**.
- **The weighing**: as long as the damage to the jaws and to the mane stays close, it counts. If one gets ahead of the other by more than a quarter, the more damaged part slowly heals.
- **Stages**:
  1. Jaws and mane in place: the belly is closed in behind its ribs and its armored skin.
  2. One of the two broken: the other must be finished fast, before the first grows back.
  3. Both broken: the ribs and the back of the rump fall, and the blue belly is attacked from behind.
- **What the player must understand**: alternate the colors, then go around behind.

## Level

Levels 3 and 4. The three colors of the cannons, but a single new rule, balance. At level 4: a smaller gap is allowed.

## To integrate it

- **Already there**: shapes, colors, armor, enemies that head for the player.
- **Missing**: a monster in several parts that move together; healing a part; a sign of the scales on screen (for instance two pans above her, rather than two bars); turning, or shapes for each direction.
- **To be cut up**: `#` into legs, ribs and rump. The ribs cut the blue into thin strips: it only becomes a good target (32 cells wide) once the ribs have fallen; put `b` in their place then.
- Green takes both cannons, which also hold red and blue: check by playing that firing at the jaws does not hurt the mane next to them too much.
- Shape: 80 by 110 cells, symmetrical.
