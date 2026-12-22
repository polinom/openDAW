//! The widener: the mid, high-passed at Low Bypass, through two arrays of all-pass filters (a near one up to 100 %, a far
//! one from 100 to 200 %) becomes a new side, added to the left and taken from the right. Left plus right stays the
//! input's left plus right at any width.

use dsp::biquad::{BiquadCoeff, BiquadMono, BiquadProcessor};

/// The highest sample rate the delay lines are sized for.
pub const MAX_SAMPLE_RATE: f32 = 192_000.0;

const NEAR_SIZE: usize = 2048;
const FAR_SIZE: usize = 4096;
const NEAR_DELAYS_MS: [f32; 6] = [0.53, 0.97, 1.63, 2.39, 3.71, 5.17];
const NEAR_GAINS: [f32; 6] = [0.6, -0.55, 0.5, -0.5, 0.45, -0.4];
const FAR_DELAYS_MS: [f32; 6] = [1.13, 2.71, 4.19, 6.37, 9.07, 12.91];
const FAR_GAINS: [f32; 6] = [0.6, -0.6, 0.55, -0.55, 0.5, -0.5];
/// The near array's level at 100 %.
pub const NEAR_LEVEL: f32 = 0.7;
/// The far array's level at 200 %, faded in over 100 %.
pub const FAR_LEVEL: f32 = 0.7;
const SMOOTH_SECONDS: f32 = 0.02;
const BUTTERWORTH_4: [f64; 2] = [0.541_196_100_146_197, 1.306_562_964_876_376_7];

/// A Schroeder all-pass of a fixed delay line.
pub struct AllPass<const N: usize> {
    buffer: [f32; N],
    position: usize,
    delay: usize,
    gain: f32
}

impl<const N: usize> AllPass<N> {
    fn configure(&mut self, delay: usize, gain: f32) {
        self.delay = delay.clamp(1, N - 1);
        self.gain = gain;
    }

    fn clear(&mut self) {
        self.buffer.fill(0.0);
        self.position = 0;
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let read = (self.position + N - self.delay) % N;
        let delayed = self.buffer[read];
        let inner = input + self.gain * delayed;
        let output = delayed - self.gain * inner;
        self.buffer[self.position] = inner;
        self.position = (self.position + 1) % N;
        output
    }
}

/// The widener's state, zeroed by the engine, set up by [`Widener::init`].
pub struct Widener {
    near: [AllPass<NEAR_SIZE>; 6],
    far: [AllPass<FAR_SIZE>; 6],
    high_pass: [BiquadMono; 2],
    coeff: [BiquadCoeff; 2],
    sample_rate: f32,
    smooth: f32,
    width: f32,
    bypass_hz: f32,
    mono: bool,
    near_level: f32,
    far_level: f32,
    mono_mix: f32,
    started: bool
}

impl Widener {
    pub fn init(&mut self, sample_rate: f32) {
        let sample_rate = sample_rate.min(MAX_SAMPLE_RATE);
        self.sample_rate = sample_rate;
        self.smooth = 1.0 - libm::expf(-1.0 / (SMOOTH_SECONDS * sample_rate));
        for (line, (ms, gain)) in self.near.iter_mut().zip(NEAR_DELAYS_MS.iter().zip(NEAR_GAINS)) {
            line.configure(libm::roundf(ms * 0.001 * sample_rate) as usize, gain);
        }
        for (line, (ms, gain)) in self.far.iter_mut().zip(FAR_DELAYS_MS.iter().zip(FAR_GAINS)) {
            line.configure(libm::roundf(ms * 0.001 * sample_rate) as usize, gain);
        }
        self.high_pass = [BiquadMono::new(), BiquadMono::new()];
        self.width = 1.0;
        self.set_bypass(200.0);
        self.reset();
    }

    pub fn reset(&mut self) {
        self.near.iter_mut().for_each(AllPass::clear);
        self.far.iter_mut().for_each(AllPass::clear);
        self.high_pass.iter_mut().for_each(BiquadProcessor::reset);
        self.started = false;
    }

    /// 0 leaves the input as it is, 1 is full stereo, 2 the most.
    pub fn set_width(&mut self, width: f32) {
        self.width = width.clamp(0.0, 2.0);
    }

    pub fn set_bypass(&mut self, hz: f32) {
        self.bypass_hz = hz;
        let cutoff = (hz / self.sample_rate) as f64;
        for (coeff, q) in self.coeff.iter_mut().zip(BUTTERWORTH_4) {
            coeff.set_highpass_params(cutoff, q);
        }
    }

    pub fn set_mono(&mut self, mono: bool) {
        self.mono = mono;
    }

    pub fn levels(width: f32) -> (f32, f32) {
        (NEAR_LEVEL * width.min(1.0), FAR_LEVEL * (width - 1.0).max(0.0))
    }

    pub fn process(&mut self, in_left: &[f32], in_right: &[f32], out_left: &mut [f32], out_right: &mut [f32],
                   from: usize, to: usize) {
        let (near_target, far_target) = Self::levels(self.width);
        let mono_target = if self.mono {1.0} else {0.0};
        if !self.started {
            (self.near_level, self.far_level, self.mono_mix) = (near_target, far_target, mono_target);
            self.started = true;
        }
        let smooth = self.smooth;
        for index in from..to {
            let (left, right) = (in_left[index], in_right[index]);
            let mid = 0.5 * (left + right);
            let mut source = mid as f64;
            for (filter, coeff) in self.high_pass.iter_mut().zip(self.coeff.iter()) {
                source = filter.process_frame(coeff, source);
            }
            let mut near = source as f32;
            for line in self.near.iter_mut() {
                near = line.process(near);
            }
            let mut far = source as f32;
            for line in self.far.iter_mut() {
                far = line.process(far);
            }
            self.near_level += (near_target - self.near_level) * smooth;
            self.far_level += (far_target - self.far_level) * smooth;
            self.mono_mix += (mono_target - self.mono_mix) * smooth;
            let keep = 1.0 - self.mono_mix;
            let added = (self.near_level * near - self.far_level * far) * keep;
            out_left[index] = left - self.mono_mix * (left - mid) + added;
            out_right[index] = right - self.mono_mix * (right - mid) - added;
        }
    }
}
