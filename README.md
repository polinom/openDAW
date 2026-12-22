# Layered Snare

A layered snare instrument for [openDAW](https://opendaw.studio), packed as an `.odplug`. Stack up to three
layers, give each its own body, and lead into the hit with a reversed snare, a riser, a suck, a flam or a ruff.
Natural snares, junkyard snares and punchy, clipped electronic snares all come from the same device.

Built on the openDrum engine and editor of openDAW, in the manner of the openDrum Tambourine: a LAYERS list
(Type, Level, Pan, Mute, Solo, Invert per layer), LAYER and PRE pages with every control of the chosen layer, and a
picture of the hit that plays it when pressed.

## Install

Download `polinom.layeredsnare-<version>.odplug` from the [releases](../../releases), open openDAW's dashboard, go to
the odPlug tab and install it. Layered Snare then appears among the instruments.

## Bodies

Every layer has one of 17 bodies, each a set of modes with their own levels, ring times and where they sound
(centre or edge of the head):

| Body | What it is |
|---|---|
| Maple | a warm wooden snare |
| Brass | a brass shell that rings over the head |
| Steel | a steel shell, brighter and longer |
| Piccolo | a shallow, tight, high snare |
| Field | a deep, loose marching drum |
| Deep | a fat, low rock snare |
| Cajon | the box's bass at the centre, the front plate's slap at the edge |
| Frame | a wide frame drum skin |
| Wood Block | a hollow bar of hard wood |
| Plank | a dense, dry knock |
| Steel Pipe | a free bar's modes in close pairs that beat |
| Trash Can | dense metal that rattles |
| Sheet Metal | a long thin shimmer |
| Bucket | a short, hollow plastic thud |
| 808 | the 808's two oscillators |
| 909 | the 909's two oscillators |
| Noise | a burst of noise to layer |

## Controls

**LAYERS**: Type, Level, Pan, Mute, Solo and Ø (invert the polarity) of each layer. The pill picks the layer the
LAYER and PRE sections edit.

Right-click a layer control and choose **Adjust All Layers Together** to change it on every layer at once: a choice
sets every layer to it, a number moves every layer by the same amount from where it is. The control's name then shows
⇆. **Adjust This Layer Only** goes back.

**LAYER** (per layer)

| Control | Does |
|---|---|
| Tune | the body's pitch, shown in Hz |
| Decay | how long the body rings |
| Tone | tilts the body's modes darker or brighter |
| Bend | the pitch drop at the hit, in semitones |
| Strike | soft mallet to hard stick: brighter modes and a brighter snap |
| Position | centre to edge of the head |
| Ring | the overtones over the lowest mode |
| Damp | shortens the overtones, like gel on the head |
| Wires | the snare wires' level |
| Wire Decay | how long the wires buzz |
| Wire Tone | the wires' band, low to high |
| Tension | loose wires rattle with the head and answer late, tight wires hiss at once |
| Noise | the level of the layer's own noise, under the body (the Noise, Trash Can, Sheet Metal and Bucket bodies have some of it already) |
| Noise Type | White, Pink, Brown, Crackle (sparse dust), Metal (the 808 cymbal's six squares) or Digital (sample and hold at the pitch) |
| Noise Pitch | the centre of the noise's band in Hz |
| Noise Width | narrow and pitched (0) to broad (1) |
| Noise Decay | how long the noise lasts |
| Snap | the stick's click |
| Rim | a rimshot: the hoop rings, the strike moves to the edge |
| Delay | starts this layer up to 50 ms late, for fat flams between layers |

**PRE** (per layer): what leads into the layer's hit.

| Control | Does |
|---|---|
| Type | Off, Reverse (the layer played backwards into the hit), Riser (a noise sweep up), Suck (reversed noise), Flam (one grace note), Ruff (two grace notes) |
| Sync | Free, or the length in note values at the project's tempo (1/64 to 1 bar) |
| Length | the pre-attack's length in ms when Sync is Free |
| Amount | its level |
| Tone | its low-pass, dark to bright |
| Curve | how late (above 0) or early (below 0) it rises |

Every layer hits together, **after the longest pre-attack** of the layers that sound, so each pre-attack plays in full
and ends on the hit; a shorter one starts later. Move the notes earlier by that length to keep the hit on the grid.

**SMACK**: Punch (above 0 cuts the tail for a tighter hit, below 0 softens the attack), Room (a small room),
Drive (saturation in dB) and Clip (a hard clipper for a loud, flat smack).

**PLAY**: Volume, Width (spreads the wires and the room), Velocity (how much the key velocity matters), Mode
(Mono, Poly, Gate) and Align: at every hit the louder layers go first and each other layer's polarity is turned so its
first 20 ms add to them rather than cancel.

## Build

Needs Node 22+, Rust nightly with `rust-src` and the `wasm32-unknown-unknown` target, and optionally binaryen's
`wasm-opt`.

```sh
npm install
npm run build        # dist/polinom.layeredsnare-<version>.odplug
npm run check        # type-checks the editor
cargo test -p opendrum -p opendrum-device   # the engine's and the schema's tests
cargo run --release -p opendrum --example demo -- demo.wav
```

`tools/params.py` writes `schema.json` and `vendor/opendrum-device/src/layered_snare.rs` from one table of the
parameters. Run it after changing a parameter. Keep the names and descriptions of released parameters as they are:
openDAW only upgrades an installed plugin in place when its schema is unchanged.

`vendor/` holds openDAW's openDrum engine crates (only the common blocks and Layered Snare's engine) and
`editor/opendrum/` its editor, both from openDAW.

## License

AGPL-3.0-or-later, as openDAW, whose code it builds on.
