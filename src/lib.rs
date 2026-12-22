//! Weite, a mono-safe stereo widener for openDAW.

#![cfg_attr(target_family = "wasm", no_std)]

pub mod widener;

use abi::{bool_value, float_value, AudioEffect, Block, ParamValue};
use math::value_mapping::{Exponential, Linear};
use widener::Widener;

const WIDTH_FIELD: [u16; 1] = [10];
const BYPASS_FIELD: [u16; 1] = [11];
const MONO_FIELD: [u16; 1] = [12];
const SCOPE_FIELD: [u16; 1] = [0];

pub const WIDTH_MAPPING: Linear = Linear {min: 0.0, max: 200.0};
pub const BYPASS_MAPPING: Exponential = Exponential {min: 20.0, max: 20_000.0};

/// Points of the stereo field the editor draws, each a left and right sample, then the correlation.
pub const SCOPE_POINTS: usize = 256;
const SCOPE_STEP: u32 = 4;
const CORRELATION_SECONDS: f32 = 0.3;

pub struct State {
    widener: Widener,
    width_id: u32,
    bypass_id: u32,
    mono_id: u32,
    scope_id: u32,
    scope_ptr: u32,
    scope_index: usize,
    scope_skip: u32,
    correlation_coeff: f32,
    sum_lr: f32,
    sum_ll: f32,
    sum_rr: f32
}

pub struct Weite;

impl Weite {
    fn scope(state: &mut State, left: &[f32], right: &[f32], from: usize, to: usize) {
        if state.scope_ptr == 0 {state.scope_ptr = abi::broadcast_ptr(state.scope_id)}
        if state.scope_ptr == 0 || !abi::broadcast_active(state.scope_id) {return}
        let scope = unsafe { core::slice::from_raw_parts_mut(state.scope_ptr as *mut f32, SCOPE_POINTS * 2 + 1) };
        let coeff = state.correlation_coeff;
        for index in from..to {
            let (l, r) = (left[index], right[index]);
            state.sum_lr += (l * r - state.sum_lr) * coeff;
            state.sum_ll += (l * l - state.sum_ll) * coeff;
            state.sum_rr += (r * r - state.sum_rr) * coeff;
            state.scope_skip += 1;
            if state.scope_skip >= SCOPE_STEP {
                state.scope_skip = 0;
                scope[state.scope_index * 2] = l;
                scope[state.scope_index * 2 + 1] = r;
                state.scope_index = (state.scope_index + 1) % SCOPE_POINTS;
            }
        }
        let energy = libm::sqrtf(state.sum_ll * state.sum_rr);
        scope[SCOPE_POINTS * 2] = if energy > 1.0e-9 {state.sum_lr / energy} else {1.0};
    }
}

impl AudioEffect for Weite {
    type State = State;

    fn init(state: &mut State, sample_rate: f32) {
        state.widener.init(sample_rate);
        state.width_id = abi::bind_parameter(&WIDTH_FIELD);
        state.bypass_id = abi::bind_parameter(&BYPASS_FIELD);
        state.mono_id = abi::bind_parameter(&MONO_FIELD);
        state.scope_id = abi::bind_broadcast(&SCOPE_FIELD, (SCOPE_POINTS * 2 + 1) as u32);
        state.correlation_coeff = 1.0 - libm::expf(-1.0 / (CORRELATION_SECONDS * sample_rate));
    }

    fn parameter_changed(state: &mut State, id: u32, value: ParamValue) {
        if id == state.width_id {
            state.widener.set_width(float_value(value, &WIDTH_MAPPING) * 0.01);
        } else if id == state.bypass_id {
            state.widener.set_bypass(float_value(value, &BYPASS_MAPPING));
        } else if id == state.mono_id {
            state.widener.set_mono(bool_value(value));
        }
    }

    fn reset(state: &mut State) {
        state.widener.reset();
    }

    fn process_audio(state: &mut State, output: [&mut [f32]; 2], block: &Block) {
        let Some(input) = abi::resolve_input(abi::MAIN_INPUT) else {return};
        let [in_left, in_right] = input.channels();
        let [out_left, out_right] = output;
        let (from, to) = (block.s0 as usize, block.s1 as usize);
        state.widener.process(in_left, in_right, out_left, out_right, from, to);
        Self::scope(state, out_left, out_right, from, to);
    }
}

abi::export_audio_effect!(Weite);
