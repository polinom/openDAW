//! Layered Snare as a device: the Layered Snare engine of `vendor/opendrum` behind the shared openDrum device glue.

#![cfg_attr(target_family = "wasm", no_std)]

opendrum_device::export_device!(opendrum::layered_snare::LayeredSnare);
