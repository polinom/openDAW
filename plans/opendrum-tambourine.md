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
2. Tune reaches down to 0.25 (two octaves) for congas and hand drums, the key still transposes all of it.
3. New defaults, Igor's pick of four woodier versions ("keep D but higher pitch"): Type Muted, Tune 1.2, Density
   0.6, Ring 0.35, Bright 0.42, Shake 0.28, Head 0.45, Head Tune 1.5, Spread 0.12, Click 0.3, Width 0.6 (Igor: "spread it"), Frame 0.5.
4. Both are schema changes, an installed .odplug has to be removed and installed again once.
5. Acceptance: the frame alone knocks between 250 Hz and 1.2 kHz and dies within 150 ms, every extreme (Tune 0.25,
   Frame 1) stays bounded, the render test pins the new defaults.
