# Weite

A mono-safe stereo widener for [openDAW](https://opendaw.studio), packed as an `.odplug`. It widens mono and stereo
sounds up to 200 %, and the stereo it adds cancels completely when the output is summed to mono: the mono sum is the
original signal, at any setting.

## Install

Download `polinom.weite-<version>.odplug` from the [releases](../../releases), open openDAW's dashboard, go to the
odPlug tab and install it. Weite then appears among the audio effects.

## Controls

| Control | Does |
|---|---|
| Width | 0 % leaves the signal as it is, 100 % is full stereo, up to 200 % is exaggerated |
| Low Bypass | frequencies below it are not widened and stay centred (20 Hz to 20 kHz, 200 Hz by default) |
| Mono | plays the output summed to mono, to hear how it sounds there |

The display shows the output's stereo field (mid up, side across) and, below it, the correlation of left and right
(+1 is mono, 0 is fully wide, below 0 would lose level in mono).

## How it works

The mid of the input (left plus right), high-passed at Low Bypass, runs through two arrays of all-pass filters. Their
output is a new side: added to the left and taken from the right. Left plus right therefore stays exactly what came in,
so nothing of the widening is left in mono, and nothing of the original is lost.

- Up to 100 % a near array (six all-passes of 0.5 to 5 ms) fades in. It turns the phase of every frequency a different
  way, so each frequency leans to a side of its own, without the echo of a delay.
- From 100 to 200 % a far array (six all-passes of 1 to 13 ms) fades in, subtracted from the near one, for a wider,
  more diffuse image. At 200 % left and right are close to uncorrelated.
- An all-pass changes only the phase, so the added side is as loud as the mid at every frequency. Each channel on its
  own gets a slight comb-like colour, which averages out over a few semitones and cancels in mono.
- The input's own side is kept as it is.

Summed to stereo speakers the output gets about 1 dB louder at 100 % and 2 dB at 200 %; in mono it is unchanged.

## Build

Needs Node 20+, Rust nightly with `rust-src` and `wasm-opt` from binaryen (optional).

```
npm install
npm run build        # dist/polinom.weite-<version>.odplug
npm run check        # type-checks the editor
cargo test --release # the DSP: mono sum, width, low bypass, mono check
```

`cargo run --release --example render -- in.f32 out.f32 48000 <width %> <bypass Hz> [mono]` renders raw interleaved
stereo float files through the DSP.

## License

AGPL-3.0-or-later, as openDAW.
