// its own test binary: the native base frequency is process wide
mod common;
use common::*;
use device_bogen::device::param;

#[test]
fn the_sympathetic_strings_follow_a_new_base_frequency() {
    abi::set_native_base_frequency(440.0);
    let mut state = patched(&VIOLIN);
    set_int(&mut state, param::BODY, 0);
    set(&mut state, param::SYMPATHETIC, 1.0);
    set(&mut state, param::RING, 0.0);
    set(&mut state, param::VIBRATO, 0.0);
    set(&mut state, param::DETUNE, 0.0);
    render(&mut state, 4_800);
    abi::set_native_base_frequency(428.0);
    hold(&mut state, 81, 0.6);
    note_off(&mut state, 1);
    let (left, right) = render(&mut state, 72_000);
    let ringing = mono(&left, &right);
    let found = pitch(&ringing[36_000..]).expect("the open strings ring after the bow lifts");
    let off = 1200.0 * (found / 428.0).log2();
    let from_grid = off - 100.0 * (off / 100.0).round();
    abi::set_native_base_frequency(440.0);
    assert!(from_grid.abs() < 15.0, "rings at {} Hz, {} cents off the A = 428 Hz grid", found, from_grid);
}
