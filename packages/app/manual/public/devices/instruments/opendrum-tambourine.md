# openDrum Tambourine

Jingles that collide at random: struck, shaken, rolled or swirled tambourines of brass, steel, taped jingles, seeds or
sleigh bells, with or without a head. Every hit has its own collisions.

---

## 0. Overview

_openDrum Tambourine_ plays one hit per note. The display shows the hit the current values make, with its level over
time. Press the display to play the hit, in Gate it sounds as long as you hold it.

The strike rings every jingle at once. Then the jingles keep colliding for as long as the shake lasts, fewer and softer
as it fades. Each collision rings one of four pairs of jingles, and the pairs are detuned a little differently on every
hit, so no two hits sound the same.

1. The key moves the jingles' pitch, key 60 plays every layer at its Tune.
2. In a Playfield pad, every hit plays at Tune.
3. Every value can be automated.

Example uses:

1. A struck tambourine on 2 and 4 (the defaults, fitted to a recording of a real tambourine)
2. Congas or hand drums: Head and Frame up, Head Tune, Density and Click down, a short Shake
3. A shaken tambourine on 8ths or 16ths: a short Shake, a little Swell and no Head
4. A thumb roll: a long Shake with a high Density
5. A small, bright headless tambourine: Tune up, Bright up, Head at 0
6. A shaker: Type Seeds, Gesture Shake, Head at 0
7. Sleigh bells: Type Sleigh, Gesture Roll, a long Shake
8. A cabasa: Type Beads, Gesture Triplet, Head at 0
9. A broom of leaves: Type Leaves, Head at 0, Shake and Density up, a little Swell for a softer brush

For one material alone (6 to 9), set the Type of layer 1 and turn the Level of layers 2 and 3 down.

---

## 1. Layer

Three layers of jingles sound together, each shaken on its own. LAYERS shows every layer's Type, Level and Pan in a
row (Pan sets the side the layer sits on, Width spreads its jingles around it),
its coloured button (Layer 1, 2 or 3) chooses which layer the LAYER section next to it edits; the chosen row lights up
in the layer's colour and points into that section, which takes the layer's colour and names the layer's Type. The display draws the chosen layer's own hit in its colour (a
dashed level curve) over the whole hit. The **Mute** and **Solo** buttons, the same as on a track, mute or solo a
layer (with any layer soloed only the soloed ones sound); the other layers keep their level. Every layer collides on its own, so two layers alike add up
instead of cancelling. A layer at Level 0 is silent.

1. **Type**: what the layer's jingles are made of.
    1. **Brass**: a classic metallic tambourine.
    2. **Steel**: higher, brighter jingles that ring longer.
    3. **Muted**: taped or damped jingles, short and dull.
    4. **Seeds**: grains that rattle without ringing, a shaker or a maraca.
    5. **Sleigh**: lower, longer ringing sleigh bells.
    6. **Bronze**: lower and darker jingles.
    7. **Wood**: dry wooden rattles.
    8. **Beads**: plastic beads like a cabasa, between Seeds and Wood.
    9. **Leaves**: a broom of dry leaves, a soft rustle of noise without ringing jingles. Ring sets how long each
       rustle lasts, Tune and Bright move its band. Layered under metal jingles it softens them like a real
       tambourine.
    10. **Natural**: jingles measured on a real tambourine, ringing evenly, the first layer of the default.
    11. **Crisp**: jingles measured on a brighter, smaller tambourine.
2. **Level**: the level of the layer. The swell of the collisions follows the layers by their levels.
3. **Tune**: the pitch of the layer's jingles, from large and dark (two octaves down) to small and bright (an octave
   up), shown as the note of the lowest partial at key 60 (C3), with its cents. Dragging moves it in semitones,
   double-click to type a note ("C#7", "Bb6 -20") or a frequency ("4.2k", "3800 Hz"); hover it for its frequency.
4. **Ring**: how long a jingle rings after a collision, the higher partials ring shorter (alike for Natural and
   Crisp).
5. **Bright**: the balance of high against low partials.
6. **Metal**: lower damps the jingles and darkens them, so they sound less metallic.
7. **Spread**: how far the jingles are detuned from each other, from one clean pitch to a wide shimmer.
8. **Click**: the level of the contact noise when the layer's jingles collide.
9. The layer's shake, see Shake below.

---

## 2. Body

1. **Head**: the level of the skin's thump. 0 is a headless tambourine.
2. **Head Tune**: the pitch of the skin and the frame, shown and typed as a note or in Hz like Tune.
3. **Frame**: the knock of the wooden frame, struck with the skin and tapped by every jingle that hits it. 0 is a
   frame you don't hear, higher makes the tambourine woodier.

---

## 3. Shake

Every layer has its own shake, set in the LAYER section. The head and the frame follow the strokes of all layers by
their levels.

1. **Gesture**: how the tambourine moves.
    1. **Hit**: one strike, then the jingles settle.
    2. **Shake**: a stroke out and a softer stroke back.
    3. **Roll**: strokes that go on at Rate for as long as the shake lasts.
    4. **Swirl**: a circular motion, the collisions swell and ebb at Rate without strokes.
    5. **Triplet**: three strokes, each softer than the one before.
2. **Rate**: the strokes per second of Shake, Roll, Swirl and Triplet.
3. **Density**: how often the jingles collide, from a few rattles to a thick wash of noise at the top.
4. **Strike**: how hard each stroke rings every jingle at once. Lower it for a softer, grainier sound.
5. **Swell**: how long the collisions build up before they fade. At 0 the hit starts with a strike, longer values
   soften the strike into a shake.
6. **Shake**: how long the jingles keep colliding.
7. **Curve**: the shape of the fade, from a fast drop with a tail to a straight fall.

---

## 4. Play

1. **Volume**: the level of the device.
2. **Width**: spreads the four jingle pairs from the centre to across the stereo field, the click and the skin stay
   centred. The mono sum stays the same. The track pans the whole device.
3. **Velocity**: how much the note's velocity changes the level.
4. **Mode**:
    1. **Mono**: a new note cuts the ringing one.
    2. **Poly**: hits ring on and overlap.
    3. **Gate**: as Mono, and the hit is cut short when its note ends.
