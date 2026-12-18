# Bogen: a bowed string instrument

A stock instrument that models bowed strings, with the construction of the instrument open to the user: how many
strings and their tuning, the body, the string material and how the finger stops the string. It covers the violin
family and viols, the Chinese huqin (erhu, gaohu, zhonghu, banhu), morin khuur, sarangi, kemenche, rebab, and any
bowed instrument in between. Built the same way as Guitar: a stock plugin in crates/stock-devices/device-bogen with a
heap-free Rust crate, a plugin.json, a schema.json and an editor on the plugin editor API.

## Model

1. Each string is a bowed waveguide (McIntyre, Schumacher and Woodhouse; Smith): two delay lines, from the bow to the
   nut and from the bow to the bridge, meet at the bow. The bow-string junction is a friction table (the STK bowed
   string's) driven by the difference between bow and string velocity. Pressure sets the table's slope, the slope is
   scaled by the bow speed so that Pressure works the same at every Speed. Too little Pressure breaks the Helmholtz
   motion into a higher mode, like a real bow.
2. The bridge reflects through a one-pole lowpass (Brightness, the string material) and a loss tuned to the material's
   T60, then three allpasses for stiffness. The nut reflects hard on an open string; a stopped string reflects through
   a softer, lossy finger (Finger).
3. Tuning is analytic: the loop is one period minus the phase delays of the bridge, finger and stiffness filters,
   split at the contact point. A measured correction of a few cents per kHz takes out the junction's sharpening. The
   lines are read with a third order Lagrange interpolator and their lengths move every 16 samples, so slides,
   vibrato and scoops are continuous.
4. Notes find strings like a player: the highest string tuned at or below the note, a free one for double stops.
   Mono plays one bow with a held-note stack and legato slides, Poly six free voices.
5. The bow is played by a hand: bow speed, pressure, vibrato rate and depth wander slowly, the hair adds noise into
   the string, and each slip sounds a short grain of rosin crackle and comes a little early or late (Noise, 0 is a
   clean bow), louder in the attack and toward the bridge, through the string's bridge loss. The contact point also tilts the tone (brighter sul ponticello, rounder sul tasto) and the
   bow grips harder near the bridge, after Schelleng.
6. Strokes: arco with alternating bow direction, tremolo (bow reversals at a rate), spiccato (one bounce), pizzicato
   (a pluck into the same waveguide).
7. Body: a dense modal bank per body, so that partials come out uneven and vibrato moves them through the
   resonances like on a real instrument. The few low modes of the table (violin A0, CBR, B1-, B1+; the snakeskin
   drums of the huqin; ...) stay as signature modes, sixty more are scattered with a fixed seed, denser toward the
   top as on a plate, with a Q that falls with frequency and gains that follow the table's envelope (the bridge hill)
   with random sign. The bank is normalised by its pink weighted response, then trimmed per body. One body per ear
   with slightly shifted modes. Size scales the modes, Resonance their decay, Mute damps the bridge.
8. Sympathetic strings: a Karplus-Strong loop on every open string, fed by the body.
9. Output: DC blocking, a limiter and a soft clip, like Atem.

## Acceptance

- `cargo test -p device-bogen`: fourteen instruments in tune within 8 cents across their ranges at a sane level, the
  lowest double bass note at 192 kHz, speed dynamics, live pressure, a feather-light bow breaks the tone, contact
  brightness, string choice and double stops, mono legato and back to the held note, a poly chord, release frees the
  voice, open strings ring longer, reset is silent, pizzicato, spiccato and tremolo, sympathy, vibrato, scoop, maqam
  Rast, every body at a similar level, random extreme settings bounded at 44.1 and 192 kHz.
- `tests/parameters.rs`: each of the 37 parameters changes the sound where it acts, the continuous ones also on a held
  note as a modulator would, and Mute, Brightness, Volume, Attack, Release and Width move it the intended way.
- `tests/base.rs`: the sympathetic strings retune when the project's base frequency changes.
- `param-mapping-parity.test.ts` drives every Bogen parameter through the real wasm module.
- `PluginApi.test.ts` (scripting): a violin and an erhu are created, their knobs set and read back.
- Manual check in the studio: add Bogen, choose each instrument from the display, play, turn every knob while a note
  sounds.

## AI-assisted process

Claude (Opus) designed the model from the bowed string literature and the STK bowed string, wrote the crate, tuned it
against native tests (YIN pitch, RMS, spectral centroid), and wired the schema, editor and manual following the
Guitar and Atem devices. The human contributor set the scope and reviews every line before submitting.
