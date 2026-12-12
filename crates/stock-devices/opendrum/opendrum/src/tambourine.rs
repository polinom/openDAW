//! openDrum Tambourine: jingles that collide at random while the shake lasts (stochastic collisions in the manner of
//! Perry Cook's PhISEM). The strike excites every jingle at once, then collisions fall in at Density and thin out
//! over Shake (Swell lets them build up first). Each collision rings one of three jingle pairs, six inharmonic
//! partials scaled by Tune that ring for Ring (higher partials shorter), plus a bright contact click. Head adds the
//! thump of a skin. Every hit has its own collisions and its own slight detuning of the jingle pairs.

use dsp::hit_envelope::HitEnvelope;
use dsp::noise::WhiteNoise;
use dsp::svf::{Svf, SvfCoefficients};
use crate::common::Cut;
use crate::common::Play;

pub const VOICES: usize = 8;

// the partials of a brass zil in Hz and their levels
const PARTIALS: [f32; 6] = [2350.0, 3920.0, 5600.0, 8100.0, 10500.0, 12900.0];
const LEVELS: [f32; 6] = [0.7, 0.55, 1.0, 0.8, 0.55, 0.4];
const PAIRS: usize = 4;
// every partial of every pair is detuned by up to this ratio, new on every hit
const DETUNE: f32 = 0.07;
// collisions per second at full energy, Density 0 to 1
const RATE_MIN: f32 = 60.0;
const RATE_MAX: f32 = 2400.0;
// the head's two lowest modes in Hz and their ring times in seconds
const HEAD_MODES: [f32; 2] = [185.0, 296.0];
const HEAD_RINGS: [f32; 2] = [0.11, 0.06];
const SLAP_DECAY: f32 = 0.006;
const SLAP_TOP: f32 = 1800.0;
const CLICK_LOW: f32 = 3500.0;
const CLICK_HIGH: f32 = 14000.0;
// a contact is a burst of noise this long
const CLICK_DECAY: f32 = 0.0025;
// collisions that pile up in the ringing jingles are turned down by this power of their overlap
const PILE_UP: f32 = 0.35;
// Bright tilts the partials by this exponent over the lowest one
const TILT_RANGE: f32 = 1.2;
const OUTPUT_GAIN: f32 = 0.3;
const HEAD_GAIN: f32 = 1.6;
const CLICK_GAIN: f32 = 2.2;
const ENERGY_FLOOR: f32 = 0.0005;
const RING_FLOOR: f32 = 0.00002;
// in Gate a hit ends this fast when its note ends
const RELEASE: f32 = 0.002;

/// Times in seconds, Volume in dB, Tune as a frequency ratio, the rest 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct TambourineParams {
    pub tune: f32,
    pub density: f32,
    pub ring: f32,
    pub bright: f32,
    pub swell: f32,
    pub shake: f32,
    pub head: f32,
    pub volume: f32,
    pub velocity: f32,
    pub play: Play
}

impl Default for TambourineParams {
    fn default() -> Self {
        Self {
            tune: 1.0, density: 0.45, ring: 0.3, bright: 0.5, swell: 0.0, shake: 0.18, head: 0.2,
            volume: 0.0, velocity: 0.5, play: Play::Mono
        }
    }
}

// rings a unit impulse as a sine of amplitude 1
#[derive(Clone, Copy, Default)]
struct Mode {
    a1: f32,
    a2: f32,
    gain: f32,
    y1: f32,
    y2: f32
}

impl Mode {
    fn tune(&mut self, frequency: f32, ring: f32, sample_rate: f32) {
        if frequency >= sample_rate * 0.45 {
            *self = Self::default();
            return;
        }
        let omega = core::f32::consts::TAU * frequency / sample_rate;
        let radius = libm::expf(-6.91 / (ring.max(0.001) * sample_rate));
        self.a1 = 2.0 * radius * libm::cosf(omega);
        self.a2 = -radius * radius;
        self.gain = libm::sinf(omega);
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let value = input * self.gain + self.a1 * self.y1 + self.a2 * self.y2;
        self.y2 = self.y1;
        self.y1 = value;
        value
    }

    fn energy(&self) -> f32 {self.y1.abs() + self.y2.abs()}
}

#[derive(Clone, Copy, Default)]
struct Voice {
    active: bool,
    id: u32,
    age: u32,
    level: f32,
    elapsed: u32,
    transpose: f32,
    strike: f32,
    detune: [[f32; 6]; PAIRS],
    jingles: [[Mode; 6]; PAIRS],
    head: [Mode; 2],
    head_level: f32,
    energy: HitEnvelope,
    random: WhiteNoise,
    contact: f32,
    click: [Svf; 2],
    slap: Svf,
    cut: Cut
}

impl Voice {
    fn start(&mut self, id: u32, age: u32, strength: f32, transpose: f32, params: &TambourineParams, sample_rate: f32) {
        let restart = !self.active;
        self.active = true;
        self.elapsed = 0;
        self.cut.reset();
        self.id = id;
        self.age = age;
        self.level = strength;
        self.transpose = transpose;
        self.random.reset(age.wrapping_mul(0x27D4_EB2F) ^ 0x7A3B);
        self.detune = core::array::from_fn(|_| core::array::from_fn(|_| 1.0 + self.random.next() * DETUNE));
        if restart {
            self.jingles = [[Mode::default(); 6]; PAIRS];
            self.head = [Mode::default(); 2];
            self.contact = 0.0;
            self.click.iter_mut().for_each(|filter| filter.reset());
            self.slap.reset();
        }
        let swell = params.swell.max(0.0);
        self.strike = 1.0 / ((1.0 + swell * 100.0) * PAIRS as f32);
        self.head_level = params.head.clamp(0.0, 1.0);
        self.energy.set(swell, 0.0, params.shake.max(0.005), sample_rate);
        self.energy.set_floor(ENERGY_FLOOR);
        self.energy.trigger(1.0);
    }

    fn tune(&mut self, params: &TambourineParams, sample_rate: f32) {
        let scale = params.tune * libm::exp2f(self.transpose / 12.0);
        for (pair, detunes) in self.jingles.iter_mut().zip(self.detune.iter()) {
            for ((mode, partial), detune) in pair.iter_mut().zip(PARTIALS.iter()).zip(detunes.iter()) {
                let ring = params.ring * libm::sqrtf(PARTIALS[0] / partial);
                let (y1, y2) = (mode.y1, mode.y2);
                mode.tune(partial * scale * detune, ring, sample_rate);
                (mode.y1, mode.y2) = (y1, y2);
            }
        }
        for ((mode, frequency), ring) in self.head.iter_mut().zip(HEAD_MODES.iter()).zip(HEAD_RINGS.iter()) {
            let (y1, y2) = (mode.y1, mode.y2);
            mode.tune(frequency * scale, *ring, sample_rate);
            (mode.y1, mode.y2) = (y1, y2);
        }
    }

    #[inline]
    fn render(&mut self, shape: &Shape) -> f32 {
        self.elapsed = self.elapsed.saturating_add(1);
        let energy = self.energy.next();
        let mut impulses = [0.0; PAIRS];
        let mut contact = 0.0;
        if self.elapsed == 1 {
            impulses = [self.strike; PAIRS];
            contact = self.strike;
        }
        if energy > 0.0 && (self.random.next() + 1.0) * 0.5 < shape.rate * energy {
            let amplitude = shape.collision * energy * (0.4 + 0.6 * (self.random.next() + 1.0) * 0.5);
            let signed = if self.random.next() < 0.0 {-amplitude} else {amplitude};
            let pair = (((self.random.next() + 1.0) * 0.5 * PAIRS as f32) as usize).min(PAIRS - 1);
            impulses[pair] += signed;
            contact = contact.max(amplitude);
        }
        let mut jingles = 0.0;
        for (pair, impulse) in self.jingles.iter_mut().zip(impulses.iter()) {
            for (mode, level) in pair.iter_mut().zip(shape.levels.iter()) {
                jingles += mode.process(*impulse * level);
            }
        }
        self.contact = (self.contact * shape.click_decay).max(contact);
        let noise = self.random.next() * self.contact;
        let clicked = self.click[0].process(noise, &shape.click[0]).high;
        let clicked = self.click[1].process(clicked, &shape.click[1]).low * shape.click_gain;
        let mut value = jingles + clicked;
        if self.head_level > 0.0 {
            let strike = if self.elapsed == 1 {self.level.min(1.0) * self.head_level} else {0.0};
            let body = self.head.iter_mut().map(|mode| mode.process(strike)).sum::<f32>();
            let skin = self.random.next() * libm::expf(-(self.elapsed as f32) * shape.slap_decay) * self.head_level;
            value += (body + self.slap.process(skin, &shape.slap).low) * HEAD_GAIN;
        }
        let cut = self.cut.next();
        if self.cut.is_done() || (self.energy.is_idle() && self.ringing() < RING_FLOOR) {self.active = false;}
        value * self.level * cut
    }

    fn ringing(&self) -> f32 {
        self.jingles.iter().flatten().chain(self.head.iter()).map(Mode::energy).sum()
    }
}

// the per block values every voice renders with
struct Shape {
    rate: f32,
    collision: f32,
    levels: [f32; 6],
    click_gain: f32,
    click_decay: f32,
    click: [SvfCoefficients; 2],
    slap: SvfCoefficients,
    slap_decay: f32
}

pub struct Tambourine {
    sample_rate: f32,
    voices: [Voice; VOICES],
    hits: u32
}

impl Tambourine {
    pub fn new(sample_rate: f32) -> Self {Self {sample_rate, voices: [Voice::default(); VOICES], hits: 0}}

    /// `velocity` 0 to 1, `transpose` in semitones (key minus 60 on a track, 0 on a Playfield pad).
    pub fn note_on(&mut self, id: u32, velocity: f32, transpose: f32, params: &TambourineParams) {
        self.hits = self.hits.wrapping_add(1);
        let strength = 1.0 - params.velocity * (1.0 - velocity.clamp(0.0, 1.0));
        let index = match params.play {
            Play::Poly => self.voices.iter().position(|voice| !voice.active).unwrap_or_else(|| {
                (0..VOICES).min_by_key(|index| self.voices[*index].age).unwrap_or(0)
            }),
            _ => 0
        };
        let (hits, sample_rate) = (self.hits, self.sample_rate);
        self.voices[index].start(id, hits, strength, transpose, params, sample_rate);
    }

    pub fn process(&mut self, params: &TambourineParams, output: &mut [f32]) {
        let sample_rate = self.sample_rate;
        let bright = params.bright.clamp(0.0, 1.0);
        let exponent = (bright - 0.5) * 2.0 * TILT_RANGE;
        let tilted: [f32; 6] = core::array::from_fn(|index| {
            LEVELS[index] * libm::powf(PARTIALS[index] / PARTIALS[0], exponent)
        });
        let power = |levels: &[f32; 6]| libm::sqrtf(levels.iter().map(|level| level * level).sum::<f32>());
        let normal = power(&LEVELS) / power(&tilted);
        let per_second = RATE_MIN + params.density.clamp(0.0, 1.0) * (RATE_MAX - RATE_MIN);
        let overlap = 1.0 + per_second * params.ring.max(0.0) / 6.91;
        let shape = Shape {
            rate: per_second / sample_rate,
            collision: libm::powf(overlap, -PILE_UP),
            levels: tilted.map(|level| level * normal),
            click_gain: CLICK_GAIN * bright * 2.0,
            click_decay: libm::expf(-1.0 / (CLICK_DECAY * sample_rate)),
            click: [CLICK_LOW, CLICK_HIGH].map(|frequency| SvfCoefficients::new(frequency.min(sample_rate * 0.4), 0.707, sample_rate)),
            slap: SvfCoefficients::new(SLAP_TOP.min(sample_rate * 0.4), 0.707, sample_rate),
            slap_decay: 1.0 / (SLAP_DECAY * sample_rate)
        };
        let volume = libm::powf(10.0, params.volume / 20.0) * OUTPUT_GAIN;
        self.voices.iter_mut().filter(|voice| voice.active).for_each(|voice| voice.tune(params, sample_rate));
        for value in output.iter_mut() {
            *value = self.voices.iter_mut().filter(|voice| voice.active)
                .map(|voice| voice.render(&shape)).sum::<f32>() * volume;
        }
    }

    pub fn is_silent(&self) -> bool {self.voices.iter().all(|voice| !voice.active)}

    voice_queries!(TambourineParams, RELEASE);
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn render(tambourine: &mut Tambourine, params: &TambourineParams, seconds: f32) -> Vec<f32> {
        tambourine.note_on(1, 1.0, 0.0, params);
        let mut output = vec![0.0; (seconds * RATE) as usize];
        tambourine.process(params, &mut output);
        output
    }

    fn rms(samples: &[f32]) -> f32 {
        libm::sqrtf(samples.iter().map(|value| value * value).sum::<f32>() / samples.len() as f32)
    }

    fn window(samples: &[f32], ms: f32, length: f32) -> f32 {
        rms(&samples[(ms * RATE / 1000.0) as usize..((ms + length) * RATE / 1000.0) as usize])
    }

    #[test]
    fn low_sample_rates_stay_finite() {
        for rate in [8_000.0, 16_000.0, 22_050.0] {
            let params = TambourineParams::default();
            let mut tambourine = Tambourine::new(rate);
            tambourine.note_on(1, 1.0, 0.0, &params);
            let mut output = vec![0.0; (0.3 * rate) as usize];
            tambourine.process(&params, &mut output);
            assert!(output.iter().all(|value| value.is_finite()), "{rate} Hz");
            assert!(output.iter().any(|value| *value != 0.0), "{rate} Hz");
        }
    }

    #[test]
    fn every_parameter_extreme_stays_finite_and_bounded() {
        let low = TambourineParams {tune: 0.5, density: 0.0, ring: 0.02, bright: 0.0, swell: 0.0, shake: 0.01,
            head: 0.0, volume: -36.0, velocity: 0.0, play: Play::Mono};
        let high = TambourineParams {tune: 2.0, density: 1.0, ring: 1.5, bright: 1.0, swell: 0.2, shake: 2.0,
            head: 1.0, volume: 0.0, velocity: 1.0, play: Play::Poly};
        for params in [low, high, TambourineParams::default()] {
            let samples = render(&mut Tambourine::new(RATE), &params, 2.0);
            assert!(samples.iter().all(|value| value.is_finite() && value.abs() < 4.0));
        }
    }

    #[test]
    fn the_default_hit_is_loud_enough_and_ends_silent() {
        let mut tambourine = Tambourine::new(RATE);
        let samples = render(&mut tambourine, &TambourineParams::default(), 1.5);
        let peak = samples.iter().fold(0.0f32, |peak, value| peak.max(value.abs()));
        assert!(peak > 0.3 && peak < 1.5, "peak {peak}");
        assert!(tambourine.is_silent());
    }

    #[test]
    fn a_longer_shake_keeps_the_jingles_going() {
        let short = render(&mut Tambourine::new(RATE), &TambourineParams::default(), 0.6);
        let long = render(&mut Tambourine::new(RATE),
            &TambourineParams {shake: 0.6, ..TambourineParams::default()}, 0.6);
        assert!(window(&long, 300.0, 50.0) > window(&short, 300.0, 50.0) * 10.0);
    }

    #[test]
    fn swell_builds_up_instead_of_striking() {
        let params = TambourineParams {swell: 0.08, shake: 0.3, head: 0.0, ..TambourineParams::default()};
        let samples = render(&mut Tambourine::new(RATE), &params, 0.3);
        assert!(window(&samples, 70.0, 10.0) > window(&samples, 0.0, 10.0) * 2.0);
    }

    #[test]
    fn tune_moves_the_jingles_up() {
        let centroid = |samples: &[f32]| {
            let changes = samples.windows(2).filter(|pair| (pair[0] < 0.0) != (pair[1] < 0.0)).count();
            changes as f32 / samples.len() as f32
        };
        let params = TambourineParams {head: 0.0, bright: 0.0, ..TambourineParams::default()};
        let low = render(&mut Tambourine::new(RATE), &params, 0.2);
        let high = render(&mut Tambourine::new(RATE), &TambourineParams {tune: 1.5, ..params}, 0.2);
        assert!(centroid(&high) > centroid(&low) * 1.2);
    }

    #[test]
    fn every_hit_has_its_own_collisions() {
        let params = TambourineParams::default();
        let mut tambourine = Tambourine::new(RATE);
        let first = render(&mut tambourine, &params, 0.3);
        let second = render(&mut tambourine, &params, 0.3);
        assert_ne!(first, second);
        assert_eq!(first, render(&mut Tambourine::new(RATE), &params, 0.3), "a fresh engine repeats exactly");
    }
}
