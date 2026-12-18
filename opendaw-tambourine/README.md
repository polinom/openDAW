# Tambourine for openDAW

openDrum Tambourine for openDAW: tambourines, shakers and sleigh bells from jingles that collide at random, struck, shaken, rolled or swirled.

An [odPlug](https://dev.opendaw.studio/docs/plugins/) plugin, id `polinom.tambourine`. Built from the same Rust DSP and editor as the stock-device version proposed to [openDAW](https://github.com/andremichelle/openDAW).

## Install

odPlugs work in openDAW's next release, at [dev.opendaw.studio](https://dev.opendaw.studio) for now.

1. Download `polinom.tambourine-<version>.odplug` from the [Releases](../../releases) page, or build it (below).
2. In openDAW, open the dashboard's **odPlug** tab, click **Install openDAW Plugin...** and pick the file.

A project that uses the plugin carries it inside its bundle, so whoever opens the project is offered to install it.

## Build

Requirements: Node 20+, Rust nightly with `rust-src` (`rustup toolchain install nightly --component rust-src`), `rustup target add --toolchain nightly wasm32-unknown-unknown`, optionally `wasm-opt` from binaryen.

```
npm install
npm run build    # writes dist/polinom.tambourine-<version>.odplug
npm run check    # type-checks the editor
```

`vendor/` holds the openDrum engine and device glue from openDAW (AGPL-3.0-or-later), and `workers/opendrum-wasm` the module the editor uses to draw the hit.

## License

AGPL-3.0-or-later, like openDAW. Copyright Igor (polinom).
