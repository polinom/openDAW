# openDrum Tambourine

An eleventh openDrum instrument, built like the other ten: an engine in `crates/stock-devices/opendrum/opendrum`
(`tambourine.rs`), its parameter table in `opendrum-device`, the display export in `opendrum-wasm` and a plugin crate
`device-opendrum-tambourine` (manifest, schema, editor). No forge schema ever existed, so there is no stock fixture.

## Design

Stochastic collisions in the manner of Perry Cook's PhISEM tambourine:

1. The strike rings every jingle at once (softened as Swell grows).
2. While the shake energy (a `HitEnvelope`, attack Swell, decay Shake) lasts, collisions fall in at random with a
   rate of 60 to 2400 per second (Density) times the energy. Each one rings one of four jingle pairs and starts a short
   band-passed noise burst (the contact, its level follows Bright).
3. A pair is six two-pole resonators at a zil's partials (2.35, 3.92, 5.6, 8.1, 10.5, 12.9 kHz times Tune and the key),
   every partial of every pair detuned by up to 7 % anew on each hit, ringing for Ring (higher partials shorter).
   Bright tilts the partials and keeps their power.
4. Head adds two low modes and a low-passed slap for a headed tambourine.
5. Collisions that pile up in long-ringing jingles are turned down by their overlap to the power 0.35, so dense
   rolls stay in level.

Parameters (box keys 10 to 20): Tune, Density, Ring, Bright, Swell, Shake, Head, Volume, Velocity, Mode, Pan.

## Acceptance

1. `cargo test -p opendrum`: seven engine tests (bounded at every extreme, low sample rates, default level and end,
   Shake, Swell, Tune, own collisions per hit) and the Gate/choke test.
2. `opendrum-render.test.ts` and `param-mapping-parity.test.ts` cover the device in the full engine.
3. Scripting parity lists `OpenDrumTambourine`; the plugin API is generated.
4. Fixtures `plugin-schemas.bin` and `all-boxes.od` regenerated.
5. Listen: a struck hit on 2 and 4, soft shaken 8ths/16ths (Swell 35 ms, Shake 90 ms, no Head) and a thumb roll
   (Shake 1.6 s, Density 0.8).

## Types, gestures and more controls

Six more values (box keys 21 to 26, Pan stays at key 20 and is not the last value, so the device names its index):

1. **Type** (Brass, Steel, Muted, Seeds, Sleigh): the partials, their levels and scales of the ring, the contact, the
   collision rate and the jingles' level. Brass is the first sound, Seeds rings for a few ms only, a shaker.
2. **Gesture** (Hit, Shake, Roll, Swirl) at **Rate** (2 to 30 strokes per second): a stroke rings every jingle again
   and its collisions fade over 0.3 of its period. Shake strokes twice (the stroke back at 0.75), Roll strokes on while
   the energy lasts, Swirl swells and ebbs the collisions without strokes and starts at a quarter of the strike.
3. **Spread** (0 to 0.2, the 0.07 of the first sound), **Click** (the contact, Bright no longer sets it, 0.5 is the
   first sound) and **Strike** (the level of every stroke).

Type and Gesture show as drop downs (`menus` in `OpenDrumEditor.Construct`).

The contact noise hissed under dense collisions, so it is shorter (1.2 ms), lower (1.6) and band-limited to 10 kHz, and
Muted and Seeds take a third of it. Seeds rings 0.08 of Ring over darker partials, pitched grains instead of noise.
`no_type_hisses` keeps every Type's spectral flatness under 0.06 (Seeds measured 0.3, Muted 0.05 before).

Short Ring hissed too (flatness 0.12 to 0.21 at 0.02 s): every jingle now rings at least 60 periods of its partial
(Seeds and Muted would otherwise have no pitch), and Ring starts at 0.05 s, below which even Brass smeared into noise.
`no_type_hisses` checks both 0.05 s and 0.3 s.

## Merged second round

1. Types Bronze, Wood and Beads and the gesture Triplet (three strokes, each 0.75 of the one before) are appended, so
   the indices of the first five types and four gestures stay.
2. **Head Tune** (key 27, 0.5 to 2) scales the skin's modes, **Curve** (key 28) shapes the fade of the shake.

## Width instead of Pan

1. Igor asked for stereo width instead of Pan, the track already pans. Pan (key 20) is deprecated and not bound, so the
   device keeps centred gains (`PANNING = usize::MAX`), and **Width** (key 29, 0 to 1, default 0) takes its place.
2. The four jingle pairs sit at -1, -1/3, 1/3 and 1 times Width, with gains 1 - spot x width and 1 + spot x width, so
   the mono sum is unchanged. The click and the skin stay centred.
3. `Engine::process_stereo` renders both sides, by default the mono render on both, the Tambourine overrides it. The
   display keeps the mono render.
4. Acceptance: a native test checks that Width spreads the jingles and keeps the mono sum, the render test that at
   Width 0 both sides match and at 1 they differ.

## Thicker Density and Leaves

1. Igor wanted Density to reach a thick noise. Density now rises exponentially from 60 to about 39,500 collisions a
   second (`RATE_MIN` x `RATE_SPAN` ^ Density). 0.45, the default, keeps the 1113 of the linear 60 to 2400, which
   Density 0.57 now reaches; below 0.45 it is sparser, above it denser than before.
2. Type **Leaves** (appended at 8, a broom of dry leaves). A first version with low, short partials sounded harsh and
   not like leaves (Igor), so Leaves rings no partials. Every collision adds a soft burst to a rustle envelope per side
   (panned like its jingle pair, so Width spreads it), which rises over 1 ms, fades over 6 ms at Ring 0.3 (Ring
   scales it) and shapes white noise band-passed from 800 Hz to 5 kHz (Tune moves the band, Bright its top). Dense
   rustles are turned down by (1 + rate x fade)^-0.75. Collisions build up over 10 ms and the strike is 0.4, so the
   hit brushes in. Per type the jingle table now holds `hit`, `top`, `onset` and `rustle`; the other types keep 1,
   10 kHz, 0 and 0, so they sound as before.
3. Acceptance: Leaves has a lower crest factor than Brass and strikes softer against its rustle, full
   Density is over 1.4 times the level of the default and that of Density 0, every type passes the hiss and level
   tests.

## Wooden frame and a new default

1. Igor found the defaults too metallic ("it should be slightly woody") and chose a wooden frame sound over darker
   presets. **Frame** (key 30, 0 to 1): five modes of a wooden frame (410 Hz to 2.55 kHz, ringing 45 to 13 ms),
   knocked with the strike and every stroke, and tapped by every collision (`FRAME_TAP` over the square root of the
   collisions per frame ring, so dense shakes stay bounded). Tune, the key and Head Tune move it like the skin.
2. Tune reaches down to 0.0625 (four octaves) for congas and hand drums and up to 4 (two octaves), the key still transposes all of it.
   Head Tune reaches up to 4 (Igor), so the skin and the frame can sit two octaves higher.
3. Defaults fitted to real tambourines (Igor: "take a realistic example and tune our device so it sounds similar").
   Reference: struck hits of two tambourines from the Versilian Community Sample Library (CC0). Features: the level
   in 10 ms steps over 500 ms, third-octave bands from 200 Hz to 16 kHz over the first 40 ms and 40 to 400 ms, and
   the correlation of the sides; a random search over every knob (400 settings, then six rounds of 360 variations of
   the best 12). Fitting the existing types (best Muted at Tune 2) left the jingles pitched where the recordings are
   clusters, so two types are measured from the recordings: **Natural** (4.04, 4.9, 6.1, 8.5, 10.1, 16.5 kHz) and
   **Crisp** (5.6, 6.36, 8.6, 11.3, 14.3, 15.5 kHz), whose partials ring alike (`fall` 0, the older types keep 0.5,
   higher partials shorter), as in the recordings (-30 dB after 265 to 340 ms in every band). Against the first
   recording the distance fell from 20.2 (Muted) to 14.6 (Natural). Igor liked the first two recordings; the default
   is the Natural fit: Tune 0.91, Density 0.56, Ring 0.33, Bright 0.96, Swell 0.01, Shake 0.81, Head 0, Spread 0.15,
   Click 0.46, Strike 0.13, Curve -0.18, Width 1, Frame 0. Crisp fits the second at Tune 1.31, Density 0.71, Ring
   0.13, Bright 0.26, Shake 0.34, Spread 0.2, Click 0.62, Strike 0.18, Curve 0.19, Width 1.
4. Both are schema changes, an installed .odplug has to be removed and installed again once.
5. Acceptance: the frame alone knocks between 250 Hz and 1.2 kHz and dies within 150 ms, every extreme (Tune 0.25,
   Frame 1) stays bounded, the render test pins the new defaults.

## Noise under the jingles

1. Igor: the recordings sound softer, "some kind of noise underneath like white or pink noise", ours "very harsh
   metallic". Measured: the spectral flatness from 3 to 16 kHz after the attack is -10 dB in the recordings and
   -21 dB for the Natural default, the jingles alone leave deep valleys between their partials.
2. **Noise** (key 31) and **Color** (key 32, pink to white): every collision feeds a noise envelope per side (panned
   like its pair) that fades with Ring, and it shapes a crossfade of white and pink noise (Paul Kellet's filter)
   band-passed from 1.5 kHz (times Tune) to 18 kHz, turned down by the square root of the overlap.
3. Refit against the first recording with the flatness in the distance: 26.1 (Natural without noise) to 15.6 (17.8 rounded), the
   flatness -9.4 dB. Default: Tune 1.67, Density 0.35, Ring 0.61, Bright 0.2, Swell 0.01, Shake 0.12, Head 0, Spread
   0.06, Click 0.43, Strike 0.92, Curve -0.57, Width 1, Frame 0, Noise 0.85, Color 0.9.
4. Acceptance: Noise flattens the spectrum more than twice, white more than pink; the hiss test keeps Noise at 0; at Width 0 both sides get the same noise.

## Metal

1. Igor: "slightly less metallic body to achieve the same sound as references". **Metal** (key 33): the jingles
   ring `METAL_FLOOR` ^ (1 - Metal) of Ring (down to 5 %, still at least 60 periods), the noise bed keeps Ring, the
   pile-up follows the shorter ring. 1 is the sound before.
2. Refit with Metal free (flatness weighted 1.5): distance 17.3 at Metal 0.97, the measures do not hear the metal.
   With Metal held at 0.55: 21.5 (Tune 1.52, Density 0.38, Ring 1.49, Bright 0.31, Swell 0.02, Shake 0.33, Spread
   0.13, Click 0.94, Strike 0.88, Curve -0.32, Noise 0.09, Color 0.82). Igor picks by ear.

## Layers

1. Igor: the noise bed kept its tail too long, the metal should be less bright, the noise should be more like the
   Leaves body, and the bodies should layer instead of choosing one Type and a noise. He chose three layer slots.
2. **Type 1-3** (keys 21, 31, 32) and **Level 1-3** (keys 34, 35, 36): every collision rings each slot that has a
   level, a slot has its own resonators, Leaves in a slot is the rustle (its fade follows Ring). Ring, Click, the
   collision rate, the contact top and the strike are the slots' values weighted by their levels. The levels are
   divided by their sum when it is above 1, the slots share their collisions and add up in phase. Noise and Color
   (keys 31 and 32 before, never released) are gone, the keys hold Type 2 and Type 3.
3. **Metal** now also tilts the partials down (1.5 per octave at 0), less metal is darker as well as shorter.
4. `MAX_PARAMS` of the openDrum device glue goes from 24 to 32, the tambourine binds 26 parameters.
5. Refit against the first two recordings with Type 1 Natural and Type 2 Leaves, Bright held at most 0.45 and Metal
   at most 0.6: distance 23.7 (21.1 with Bright free, it went to 1), flatness -10.6 dB against -10 in the recordings
   (-21 for the jingles alone). Default: Tune 2, Density 1, Ring 0.68, Bright 0.43, Swell 0.015, Shake 0.45, Head
   0.11, Head Tune 3.5, Spread 0.1, Click 0, Strike 0, Curve 0.21, Width 1, Frame 0.12, Metal 0.55, Natural at 1,
   Leaves at 0.81, Wood at 0.
6. Acceptance: Leaves layered at full level more than doubles the flatness and stops within 250 ms, at Width 0 both
   sides are equal, silent slots change nothing whatever their Type, three full slots stay bounded.

## Layer tabs

1. Igor: layers alike should not cancel each other, and he wants a tab per layer with its own jingle controls,
   Shake shared.
2. Each layer has Type, Level, Tune, Ring, Bright, Metal, Spread and Click. Layer 1 keeps the keys it had (21, 34,
   10, 12, 13, 33, 24, 25), layer 2 adds 37-42 and layer 3 43-48 (tune, ring, bright, metal, spread, click), all
   unreleased. Head, Head Tune and Frame move to a BODY section; Head Tune is now the skin's pitch on its own (0.25
   to 8, was relative to Tune), the default 7 keeps the sound.
3. Every layer collides from its own random stream with its own detuning, strike, rustle and frame taps (scaled by
   its share of the levels), so layers alike add up in power instead of in phase. The levels are divided by the
   square root of their sum above 1.
4. `OpenDrumEditor` sections take `tabs`: page n from 2 shows the parameters named with n appended, a radio group in
   the section's head switches the page, the other pages' controls get `.hidden`. `MAX_PARAMS` 40, the tambourine
   binds 38.
5. Acceptance: two Natural layers at full level sound within -2 dB to +2 dB of one, every other test kept.
6. Igor: header numbers are not obvious, and every level should stay in sight. LAYERS (`picks: "LAYER"`) shows a
   row per layer: a "Layer n" button, Type and Level; the LAYER section (`tabs: 3`) edits the chosen layer and its
   head reads "LAYER n".
7. Igor: a colour per layer, the LAYER head in the chosen layer's colour naming its Type, and the shake per layer,
   the body shared. Every layer has Gesture, Rate, Density, Strike, Swell, Shake and Curve (layer 1 keeps keys 22,
   23, 11, 26, 14, 15, 28, layer 2 adds 49-55, layer 3 56-62), its own envelope and strokes; the head and the frame
   are knocked by every layer's strokes, weighted by its share of the levels. `OpenDrumEditor` takes `pages` (a
   label, a colour per page, the parameter the head names) with `paged` and `picks` sections. `MAX_PARAMS` 56, the
   tambourine binds 52.
8. Acceptance: a second layer that rolls keeps striking at 250 ms while the first only hits.
9. Igor: the display should show the chosen layer's transient. `pages.solo` renders a second picture with the other
   layers' levels, Head and Frame at 0, drawn in the layer's colour over the whole hit in grey.
10. Igor: M and S per layer. Mute (keys 63-65) and Solo (66-68) are boolean fields, `Mapping::Toggle` reads them as
    0 or 1 (`MAX_PARAMS` 64). A muted layer, or one left out while another is soloed, keeps its place in the level
    sum, so the others do not get louder. `pages.toggles` draws them as checkboxes beside each layer's row.
    Acceptance: muting Leaves sounds like soloing Brass, and quieter than Brass with Leaves at level 0.
11. Igor: Mute and Solo look like the track header's (icons, orange and yellow, 8px), Type and Gesture menus 7px,
    roomier Layer buttons, grey LAYERS head.
12. Igor: show which panel the chosen layer opens, and tune by note. The chosen LAYERS row gets a band in the layer's
    colour that points into the LAYER section (`div.link`), whose border takes that colour. `pitches` shows Tune and
    Head Tune as the note of their lowest partial at key 60 (`OpenDrumPitch`, 60 = C3), drags in semitones, reads typed
    notes or Hz. The editor's table of lowest partials is checked against `JINGLES` by
    `the_editor_names_the_notes_of_these_partials`. Ratios stay in the schema, so no field changes.
13. Igor: a Pan per layer. Keys 69-71 (pan, pan2, pan3, bipolar), in the LAYERS rows. A layer's four jingle pairs sit
    at Pan + spot x Width (clamped to the sides), its rustle follows them; head, frame and contact stay centred.
    Acceptance: `pan_moves_a_layer_to_its_side` (hard left leaves under 5% on the right).
14. Igor: Tune 0.0625 to 4 (four octaves down, two up), Tune and Head Tune shown in Hz instead of a note (the note
    in the tooltip, notes still typed), dragged in tenths of a semitone, menu font 7.5px.

