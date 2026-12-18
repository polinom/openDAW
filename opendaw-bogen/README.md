# Bogen for openDAW

Bogen, a bowed-string physical model for openDAW, tunable to any bowed instrument: violin family, viols, erhu and huqin, morin khuur, sarangi, kemenche, rebab.

An [odPlug](https://dev.opendaw.studio/docs/plugins/) plugin, id `polinom.bogen`. Built from the same Rust DSP and editor as the stock-device version proposed to [openDAW](https://github.com/andremichelle/openDAW).

## Install

odPlugs work in openDAW's next release, at [dev.opendaw.studio](https://dev.opendaw.studio) for now.

1. Download `polinom.bogen-<version>.odplug` from the [Releases](../../releases) page, or build it (below).
2. In openDAW, open the dashboard's **odPlug** tab, click **Install openDAW Plugin...** and pick the file.

A project that uses the plugin carries it inside its bundle, so whoever opens the project is offered to install it.

## Build

Requirements: Node 20+, Rust nightly with `rust-src` (`rustup toolchain install nightly --component rust-src`), optionally `wasm-opt` from binaryen.

```
npm install
npm run build    # writes dist/polinom.bogen-<version>.odplug
npm run check    # type-checks the editor
```

The device browser shows it with the Guitar icon until openDAW has a bowed-string icon.

## License

AGPL-3.0-or-later, like openDAW. Copyright Igor (polinom).
