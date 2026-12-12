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
