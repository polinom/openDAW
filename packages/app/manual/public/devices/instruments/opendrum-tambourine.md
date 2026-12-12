# openDrum Tambourine

Jingles that collide at random: struck, shaken or rolled tambourines, with or without a head. Every hit has its own
collisions.

---

## 0. Overview

_openDrum Tambourine_ plays one hit per note. The display shows the hit the current values make, with its level over
time. Press the display to play the hit, in Gate it sounds as long as you hold it.

The strike rings every jingle at once. Then the jingles keep colliding for as long as the shake lasts, fewer and softer
as it fades. Each collision rings one of four pairs of jingles, and the pairs are detuned a little differently on every
hit, so no two hits sound the same.

1. The key moves the jingles' pitch, key 60 plays them at Tune.
2. In a Playfield pad, every hit plays at Tune.
3. Every value can be automated.

Example uses:

1. A struck tambourine on 2 and 4 (the defaults)
2. A shaken tambourine on 8ths or 16ths: a short Shake, a little Swell and no Head
3. A thumb roll: a long Shake with a high Density
4. A small, bright headless tambourine: Tune up, Bright up, Head at 0

---

## 1. Jingles

1. **Tune**: the pitch of the jingles, from large and dark to small and bright.
2. **Density**: how often the jingles collide, from a few rattles to a dense roll.
3. **Ring**: how long a jingle rings after a collision, the higher partials ring shorter.
4. **Bright**: the balance of high against low partials, and the level of the bright contact noise.

---

## 2. Shake

1. **Swell**: how long the collisions build up before they fade. At 0 the hit starts with a strike, longer values
   soften the strike into a shake.
2. **Shake**: how long the jingles keep colliding.
3. **Head**: the level of the skin's thump. 0 is a headless tambourine.

---

## 3. Play

1. **Volume**: the level of the device.
2. **Pan**: the position of the hit between left and right.
3. **Velocity**: how much the note's velocity changes the level.
4. **Mode**:
    1. **Mono**: a new note cuts the ringing one.
    2. **Poly**: hits ring on and overlap.
    3. **Gate**: as Mono, and the hit is cut short when its note ends.
