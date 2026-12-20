//! openDrum Tambourine: jingles that collide at random while the shake lasts (stochastic collisions in the manner of
//! Perry Cook's PhISEM). The strike excites every jingle at once, then collisions fall in at Density and thin out
//! over Shake (Swell lets them build up first). Each collision rings one of four jingle pairs, six partials of the
//! chosen Type scaled by Tune that ring for Ring (higher partials shorter), plus a contact click. The Gesture moves
//! the tambourine: one hit, a shake out and back, a roll or a swirl at Rate. Head adds the thump of a skin. Every hit
//! has its own collisions and its own detuning (Spread) of the jingle pairs.

use dsp::hit_envelope::HitEnvelope;
use dsp::noise::WhiteNoise;
use dsp::svf::{Svf, SvfCoefficients};
use crate::common::Cut;
use crate::common::Play;

pub const VOICES: usize = 8;

// a value of the layers, weighted by their levels
fn blend<F: Fn(&Layer) -> f32>(params: &TambourineParams, value: F) -> f32 {
    let total = params.layers.iter().map(|layer| layer.level.clamp(0.0, 1.0)).sum::<f32>();
    if total <= 0.0 {return value(&params.layers[0]);}
    params.layers.iter().map(|layer| value(layer) * layer.level.clamp(0.0, 1.0)).sum::<f32>() / total
}

/// What the jingles are made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {Brass, Steel, Muted, Seeds, Sleigh, Bronze, Wood, Beads, Leaves, Natural, Crisp}

impl Kind {
    pub fn of(value: f32) -> Self {
        match value as i32 {
            1 => Kind::Steel, 2 => Kind::Muted, 3 => Kind::Seeds, 4 => Kind::Sleigh, 5 => Kind::Bronze, 6 => Kind::Wood,
            7 => Kind::Beads, 8 => Kind::Leaves, 9 => Kind::Natural, 10 => Kind::Crisp, _ => Kind::Brass
        }
    }

    fn jingle(self) -> &'static Jingle {&JINGLES[self as usize]}
}

/// How the tambourine moves after the note starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesture {Hit, Shake, Roll, Swirl, Triplet}

impl Gesture {
    pub fn of(value: f32) -> Self {
        match value as i32 {
            1 => Gesture::Shake, 2 => Gesture::Roll, 3 => Gesture::Swirl, 4 => Gesture::Triplet, _ => Gesture::Hit
        }
    }
}

// partials in Hz, their levels, scales of the ring, the contact, the collision rate, the output and the strike, the
// top of the contact noise in Hz, seconds the collisions take to build up, the level of the rustle and the power of
// the lowest partial over a partial that scales its ring
struct Jingle {
    partials: [f32; 6],
    levels: [f32; 6],
    ring: f32,
    click: f32,
    rate: f32,
    gain: f32,
    hit: f32,
    top: f32,
    onset: f32,
    rustle: f32,
    fall: f32
}

const JINGLES: [Jingle; 11] = [
    Jingle {partials: [2350.0, 3920.0, 5600.0, 8100.0, 10500.0, 12900.0], levels: [0.7, 0.55, 1.0, 0.8, 0.55, 0.4],
        ring: 1.0, click: 1.0, rate: 1.0, gain: 1.0, hit: 1.0, top: CLICK_HIGH, onset: 0.0, rustle: 0.0, fall: 0.5},
    Jingle {partials: [3150.0, 5270.0, 7480.0, 9830.0, 12400.0, 15200.0], levels: [0.5, 0.75, 1.0, 0.9, 0.7, 0.5],
        ring: 1.6, click: 0.8, rate: 1.0, gain: 0.9, hit: 1.0, top: CLICK_HIGH, onset: 0.0, rustle: 0.0, fall: 0.5},
    Jingle {partials: [2350.0, 3920.0, 5600.0, 8100.0, 10500.0, 12900.0], levels: [1.0, 0.7, 0.5, 0.25, 0.12, 0.06],
        ring: 0.15, click: 0.35, rate: 1.0, gain: 1.6, hit: 1.0, top: CLICK_HIGH, onset: 0.0, rustle: 0.0, fall: 0.5},
    Jingle {partials: [2700.0, 4100.0, 5600.0, 7300.0, 9400.0, 12100.0], levels: [1.0, 0.9, 0.7, 0.45, 0.25, 0.12],
        ring: 0.08, click: 0.3, rate: 0.9, gain: 1.4, hit: 1.0, top: CLICK_HIGH, onset: 0.0, rustle: 0.0, fall: 0.5},
    Jingle {partials: [1850.0, 3020.0, 4460.0, 5910.0, 7720.0, 9930.0], levels: [1.0, 0.6, 0.8, 0.5, 0.4, 0.25],
        ring: 2.0, click: 0.6, rate: 0.8, gain: 0.9, hit: 1.0, top: CLICK_HIGH, onset: 0.0, rustle: 0.0, fall: 0.5},
    Jingle {partials: [1650.0, 2800.0, 4100.0, 5900.0, 7800.0, 9900.0], levels: [1.0, 0.8, 0.8, 0.55, 0.4, 0.25],
        ring: 0.75, click: 0.7, rate: 1.0, gain: 1.0, hit: 1.0, top: CLICK_HIGH, onset: 0.0, rustle: 0.0, fall: 0.5},
    Jingle {partials: [900.0, 1650.0, 2600.0, 3700.0, 5200.0, 7100.0], levels: [1.0, 0.8, 0.6, 0.45, 0.3, 0.2],
        ring: 0.06, click: 0.5, rate: 1.2, gain: 1.6, hit: 1.0, top: CLICK_HIGH, onset: 0.0, rustle: 0.0, fall: 0.5},
    Jingle {partials: [1900.0, 3300.0, 4800.0, 6600.0, 8800.0, 11500.0], levels: [1.0, 0.9, 0.75, 0.5, 0.3, 0.15],
        ring: 0.1, click: 0.35, rate: 1.0, gain: 1.5, hit: 1.0, top: CLICK_HIGH, onset: 0.0, rustle: 0.0, fall: 0.5},
    // dry leaves: no ringing partials, only the rustle and a faint contact
    Jingle {partials: [900.0, 1500.0, 2300.0, 3300.0, 4600.0, 6200.0], levels: [1.0; 6],
        ring: 1.0, click: 0.1, rate: 2.0, gain: 0.0, hit: 0.4, top: 7000.0, onset: 0.01, rustle: 1.0, fall: 0.5},
    // measured on two struck tambourines of the Versilian Community Sample Library (CC0), every partial rings as long
    Jingle {partials: [4040.0, 4900.0, 6100.0, 8500.0, 10100.0, 16500.0], levels: [0.7, 0.5, 1.0, 0.22, 0.8, 0.5],
        ring: 1.0, click: 1.0, rate: 1.0, gain: 1.0, hit: 1.0, top: CLICK_HIGH, onset: 0.0, rustle: 0.0, fall: 0.0},
    Jingle {partials: [5600.0, 6360.0, 8600.0, 11300.0, 14300.0, 15500.0], levels: [0.28, 1.0, 0.45, 0.32, 0.22, 0.4],
        ring: 1.0, click: 1.0, rate: 1.0, gain: 1.0, hit: 1.0, top: CLICK_HIGH, onset: 0.0, rustle: 0.0, fall: 0.0}
];
const PAIRS: usize = 4;
// where each jingle pair sits at full Width, -1 left to 1 right
const PAN_SPOTS: [f32; PAIRS] = [-1.0, -0.33, 0.33, 1.0];
// a stroke back is this much weaker than a stroke out
const STROKE_BACK: f32 = 0.75;
// a stroke's collisions fade over this part of its period
const STROKE_FADE: f32 = 0.3;
// a jingle rings at least this many periods, shorter it has no pitch and hisses
const MIN_CYCLES: f32 = 60.0;
// collisions per second at full energy, Density 0 to 1
// collisions per second at Density 0, rising exponentially by RATE_SPAN to Density 1 (0.45 keeps 1113 of the first
// linear 60 to 2400)
const RATE_MIN: f32 = 60.0;
const RATE_SPAN: f32 = 659.0;
// the head's two lowest modes in Hz and their ring times in seconds
const HEAD_MODES: [f32; 2] = [185.0, 296.0];
const HEAD_RINGS: [f32; 2] = [0.11, 0.06];
// the wooden frame's modes in Hz, their ring times in seconds and levels, and how hard a collision taps it
const FRAME_MODES: [f32; 5] = [410.0, 730.0, 1180.0, 1760.0, 2550.0];
const FRAME_RINGS: [f32; 5] = [0.045, 0.035, 0.026, 0.019, 0.013];
const FRAME_LEVELS: [f32; 5] = [1.0, 0.8, 0.55, 0.4, 0.25];
const FRAME_TAP: f32 = 25.0;
const FRAME_GAIN: f32 = 1.2;
const SLAP_DECAY: f32 = 0.006;
const SLAP_TOP: f32 = 1800.0;
const CLICK_LOW: f32 = 3500.0;
const CLICK_HIGH: f32 = 10000.0;
// a contact is a burst of noise this long
const CLICK_DECAY: f32 = 0.0012;
// the rustle: band of soft noise bursts in Hz, a burst's fade in seconds at Ring 0.3 and its rise
const RUSTLE_LOW: f32 = 800.0;
const RUSTLE_HIGH: f32 = 5000.0;
const RUSTLE_DECAY: f32 = 0.006;
const RUSTLE_RISE: f32 = 0.001;
const RUSTLE_GAIN: f32 = 25.0;
// Metal 0 rings the jingles this fraction of Ring
const METAL_FLOOR: f32 = 0.05;
// and tilts the partials down by this exponent over the lowest one
const METAL_TILT: f32 = 1.5;
// the bodies a hit layers, each a Type at its own level
pub const SLOTS: usize = 3;
// collisions that pile up in the ringing jingles are turned down by this power of their overlap
const PILE_UP: f32 = 0.35;
// Bright tilts the partials by this exponent over the lowest one
const TILT_RANGE: f32 = 1.2;
const OUTPUT_GAIN: f32 = 0.3;
const HEAD_GAIN: f32 = 1.6;
const CLICK_GAIN: f32 = 1.6;
const ENERGY_FLOOR: f32 = 0.0005;
const RING_FLOOR: f32 = 0.00002;
// in Gate a hit ends this fast when its note ends
const RELEASE: f32 = 0.002;

/// One body of jingles and how it is shaken: times in seconds, Tune as a frequency ratio, Spread as a detuning
/// ratio, Rate in strokes per second, the rest 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub kind: Kind,
    pub level: f32,
    pub tune: f32,
    pub ring: f32,
    pub bright: f32,
    pub metal: f32,
    pub spread: f32,
    pub click: f32,
    pub gesture: Gesture,
    pub rate: f32,
    pub density: f32,
    pub strike: f32,
    pub swell: f32,
    pub shake: f32,
    pub curve: f32,
    pub pan: f32,
    pub mute: bool,
    pub solo: bool
}

impl Layer {
    pub const fn of(kind: Kind, level: f32) -> Self {
        Self {kind, level, tune: 2.0, ring: 0.68, bright: 0.43, metal: 0.55, spread: 0.1, click: 0.0,
            gesture: Gesture::Hit, rate: 8.0, density: 1.0, strike: 0.0, swell: 0.015, shake: 0.45, curve: 0.21,
            pan: 0.0, mute: false, solo: false}
    }
}

/// Volume in dB, Head Tune as a frequency ratio, the rest 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct TambourineParams {
    pub head: f32,
    pub volume: f32,
    pub velocity: f32,
    pub play: Play,
    pub head_tune: f32,
    pub width: f32,
    pub frame: f32,
    pub layers: [Layer; SLOTS]
}

impl Default for TambourineParams {
    fn default() -> Self {
        Self {
            head: 0.11, volume: 0.0, velocity: 0.5, play: Play::Mono, head_tune: 7.0, width: 1.0, frame: 0.12,
            layers: [Layer::of(Kind::Natural, 1.0), Layer::of(Kind::Leaves, 0.81), Layer::of(Kind::Wood, 0.0)]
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
    strike: [f32; SLOTS],
    pulse: [f32; SLOTS],
    detune: [[[f32; 6]; PAIRS]; SLOTS],
    jingles: [[[Mode; 6]; PAIRS]; SLOTS],
    head: [Mode; 2],
    head_level: f32,
    frame: [Mode; 5],
    frame_level: f32,
    energy: [HitEnvelope; SLOTS],
    random: WhiteNoise,
    // every layer collides on its own, so layers alike do not cancel
    collide: [WhiteNoise; SLOTS],
    contact: f32,
    click: [Svf; 2],
    rustle: [[f32; 2]; SLOTS],
    soft: [[f32; 2]; SLOTS],
    leaves: [[[Svf; 2]; 2]; SLOTS],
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
        for (slot, (collide, layer)) in self.collide.iter_mut().zip(params.layers.iter()).enumerate() {
            collide.reset(age.wrapping_mul(0x27D4_EB2F) ^ (0x7A3B + (slot as u32).wrapping_mul(0x9E37_79B9)));
            let spread = layer.spread.max(0.0);
            self.detune[slot] = core::array::from_fn(|_| core::array::from_fn(|_| 1.0 + collide.next() * spread));
        }
        self.pulse = [1.0; SLOTS];
        if restart {
            self.jingles = [[[Mode::default(); 6]; PAIRS]; SLOTS];
            self.head = [Mode::default(); 2];
            self.frame = [Mode::default(); 5];
            self.contact = 0.0;
            self.click.iter_mut().for_each(|filter| filter.reset());
            (self.rustle, self.soft) = ([[0.0; 2]; SLOTS], [[0.0; 2]; SLOTS]);
            self.leaves.iter_mut().flatten().flatten().for_each(|filter| filter.reset());
            self.slap.reset();
        }
        self.head_level = params.head.clamp(0.0, 1.0);
        self.frame_level = params.frame.clamp(0.0, 1.0);
        for ((strike, energy), layer) in self.strike.iter_mut().zip(self.energy.iter_mut()).zip(params.layers.iter()) {
            let swell = layer.swell.max(0.0);
            let gesture = if layer.gesture == Gesture::Swirl {0.25} else {1.0};
            let jingle = layer.kind.jingle();
            *strike = layer.strike.max(0.0) * gesture * jingle.hit / ((1.0 + swell * 100.0) * PAIRS as f32);
            energy.set(swell + jingle.onset, 0.0, layer.shake.max(0.005), sample_rate);
            energy.set_curve(layer.curve);
            energy.set_floor(ENERGY_FLOOR);
            energy.trigger(1.0);
        }
    }

    fn tune(&mut self, params: &TambourineParams, sample_rate: f32) {
        let scale = libm::exp2f(self.transpose / 12.0);
        for ((pairs, detune), layer) in self.jingles.iter_mut().zip(self.detune.iter()).zip(params.layers.iter()) {
            let ring = layer.ring * libm::powf(METAL_FLOOR, 1.0 - layer.metal.clamp(0.0, 1.0));
            Self::retune(pairs, detune, layer.kind.jingle(), scale * layer.tune, ring, sample_rate);
        }
        for ((mode, frequency), ring) in self.head.iter_mut().zip(HEAD_MODES.iter()).zip(HEAD_RINGS.iter()) {
            let (y1, y2) = (mode.y1, mode.y2);
            mode.tune(frequency * scale * params.head_tune, *ring, sample_rate);
            (mode.y1, mode.y2) = (y1, y2);
        }
        for ((mode, frequency), ring) in self.frame.iter_mut().zip(FRAME_MODES.iter()).zip(FRAME_RINGS.iter()) {
            let (y1, y2) = (mode.y1, mode.y2);
            mode.tune(frequency * scale * params.head_tune, *ring, sample_rate);
            (mode.y1, mode.y2) = (y1, y2);
        }
    }

    fn retune(pairs: &mut [[Mode; 6]; PAIRS], detune: &[[f32; 6]; PAIRS], jingle: &Jingle, scale: f32, ring: f32,
              sample_rate: f32) {
        for (pair, detunes) in pairs.iter_mut().zip(detune.iter()) {
            for ((mode, partial), detune) in pair.iter_mut().zip(jingle.partials.iter()).zip(detunes.iter()) {
                let frequency = partial * scale * detune;
                let ring = (ring * jingle.ring * libm::powf(jingle.partials[0] / partial, jingle.fall))
                    .max(MIN_CYCLES / frequency);
                let (y1, y2) = (mode.y1, mode.y2);
                mode.tune(frequency, ring, sample_rate);
                (mode.y1, mode.y2) = (y1, y2);
            }
        }
    }

    #[inline]
    fn render(&mut self, shape: &Shape) -> [f32; 2] {
        self.elapsed = self.elapsed.saturating_add(1);
        let since = self.elapsed - 1;
        let mut contact = 0.0f32;
        let mut tap = 0.0;
        let mut knock = 0.0;
        let mut jingles = [0.0; 2];
        for (slot, layer) in shape.layers.iter().enumerate() {
            let energy = self.energy[slot].next();
            let mut stroke = false;
            let motion = match layer.gesture {
                Gesture::Hit => 1.0,
                Gesture::Swirl => 0.6 + 0.4 * libm::sinf(since as f32 * layer.swirl),
                Gesture::Shake | Gesture::Roll | Gesture::Triplet => {
                    let count = since / layer.period;
                    let strokes = match layer.gesture {Gesture::Shake => 2, Gesture::Triplet => 3, _ => u32::MAX};
                    if since % layer.period == 0 && count < strokes {
                        self.pulse[slot] = match layer.gesture {
                            Gesture::Triplet => libm::powf(STROKE_BACK, count as f32),
                            _ => if count % 2 == 0 {1.0} else {STROKE_BACK}
                        };
                        stroke = since > 0;
                    }
                    let pulse = self.pulse[slot];
                    self.pulse[slot] *= layer.pulse_decay;
                    pulse
                }
            };
            if since == 0 || stroke {knock += motion * layer.share;}
            if !layer.sounding {continue;}
            let mut impulses = [0.0; PAIRS];
            if since == 0 || stroke {
                let snap = if since == 0 {self.strike[slot]} else {self.strike[slot] * motion * energy};
                impulses = [snap; PAIRS];
                contact = contact.max(snap * layer.click);
                if layer.rustle > 0.0 {
                    self.rustle[slot].iter_mut().for_each(|side| *side += snap * PAIRS as f32);
                }
            }
            let collide = &mut self.collide[slot];
            if energy > 0.0 && (collide.next() + 1.0) * 0.5 < layer.rate * energy * motion {
                let swing = if layer.gesture == Gesture::Hit {1.0} else {0.3 + 0.7 * motion};
                let amplitude = layer.collision * energy * swing * (0.4 + 0.6 * (collide.next() + 1.0) * 0.5);
                let signed = if collide.next() < 0.0 {-amplitude} else {amplitude};
                let pair = (((collide.next() + 1.0) * 0.5 * PAIRS as f32) as usize).min(PAIRS - 1);
                impulses[pair] += signed;
                contact = contact.max(amplitude * layer.click);
                tap += signed * layer.tap;
                if layer.rustle > 0.0 {
                    self.rustle[slot][0] += amplitude * layer.pans[pair][0];
                    self.rustle[slot][1] += amplitude * layer.pans[pair][1];
                }
            }
            for ((pair, impulse), gains) in self.jingles[slot].iter_mut().zip(impulses.iter()).zip(layer.pans.iter()) {
                let ringing = pair.iter_mut().zip(layer.levels.iter())
                    .map(|(mode, level)| mode.process(*impulse * level)).sum::<f32>();
                jingles[0] += ringing * gains[0];
                jingles[1] += ringing * gains[1];
            }
            if layer.rustle > 0.0 {
                let first = self.random.next();
                let whites = [first, first * shape.spread[0] + self.random.next() * shape.spread[1]];
                for (side, white) in whites.into_iter().enumerate() {
                    self.rustle[slot][side] *= layer.rustle_decay;
                    self.soft[slot][side] += (self.rustle[slot][side] - self.soft[slot][side]) * shape.rustle_rise;
                    let noise = white * self.soft[slot][side];
                    let [low, high] = &mut self.leaves[slot][side];
                    let band = high.process(low.process(noise, &layer.leaves[0]).high, &layer.leaves[1]).low;
                    jingles[side] += band * layer.rustle;
                }
            }
        }
        self.contact = (self.contact * shape.click_decay).max(contact);
        let noise = self.random.next() * self.contact;
        let clicked = self.click[0].process(noise, &shape.click[0]).high;
        let mut value = self.click[1].process(clicked, &shape.click[1]).low;
        if self.frame_level > 0.0 {
            let wood = self.frame.iter_mut().zip(FRAME_LEVELS.iter())
                .map(|(mode, level)| mode.process((knock * self.level.min(1.0) + tap) * level)).sum::<f32>();
            value += wood * self.frame_level * FRAME_GAIN;
        }
        if self.head_level > 0.0 {
            let strike = knock * self.level.min(1.0) * self.head_level;
            let body = self.head.iter_mut().map(|mode| mode.process(strike)).sum::<f32>();
            let skin = self.random.next() * libm::expf(-(self.elapsed as f32) * shape.slap_decay) * self.head_level;
            value += (body + self.slap.process(skin, &shape.slap).low) * HEAD_GAIN;
        }
        let cut = self.cut.next();
        let settled = self.energy.iter().all(HitEnvelope::is_idle) && self.ringing() < RING_FLOOR;
        if self.cut.is_done() || settled {self.active = false;}
        let gain = self.level * cut;
        [(jingles[0] + value) * gain, (jingles[1] + value) * gain]
    }

    fn ringing(&self) -> f32 {
        self.jingles.iter().flatten().flatten().chain(self.head.iter()).chain(self.frame.iter()).map(Mode::energy).sum()
    }
}

// the per block values of one layer
struct LayerShape {
    sounding: bool,
    share: f32,
    gesture: Gesture,
    period: u32,
    pulse_decay: f32,
    swirl: f32,
    levels: [f32; 6],
    rate: f32,
    collision: f32,
    click: f32,
    tap: f32,
    rustle: f32,
    rustle_decay: f32,
    leaves: [SvfCoefficients; 2],
    pans: [[f32; 2]; PAIRS]
}

// the per block values every voice renders with
struct Shape {
    layers: [LayerShape; SLOTS],
    click_decay: f32,
    rustle_rise: f32,
    spread: [f32; 2],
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

    /// Renders mono, the sum of both sides at half level.
    pub fn process(&mut self, params: &TambourineParams, output: &mut [f32]) {
        let frames = output.len();
        self.render(params, frames, |index, left, right| output[index] = (left + right) * 0.5);
    }

    /// Renders stereo, Width spreads the jingle pairs from the centre to both sides.
    pub fn process_stereo(&mut self, params: &TambourineParams, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len().min(right.len());
        self.render(params, frames, |index, first, second| {
            left[index] = first;
            right[index] = second;
        });
    }

    fn render<F: FnMut(usize, f32, f32)>(&mut self, params: &TambourineParams, frames: usize, mut write: F) {
        let sample_rate = self.sample_rate;
        let weights = params.layers.map(|layer| layer.level.clamp(0.0, 1.0));
        let total = weights.iter().sum::<f32>();
        // the layers collide on their own and add up in power
        let mix = 1.0 / libm::sqrtf(total.max(1.0));
        // Mute and Solo silence layers without moving the others
        let soloed = params.layers.iter().any(|layer| layer.solo);
        let audible = params.layers.map(|layer| !layer.mute && (!soloed || layer.solo));
        let width = params.width.clamp(0.0, 1.0);
        let layers = core::array::from_fn(|slot| {
            let (layer, level) = (&params.layers[slot], weights[slot]);
            let weight = if audible[slot] {level} else {0.0};
            let jingle = layer.kind.jingle();
            let (bright, metal) = (layer.bright.clamp(0.0, 1.0), layer.metal.clamp(0.0, 1.0));
            let exponent = (bright - 0.5) * 2.0 * TILT_RANGE - (1.0 - metal) * METAL_TILT;
            let tilted: [f32; 6] = core::array::from_fn(|index| {
                jingle.levels[index] * libm::powf(jingle.partials[index] / jingle.partials[0], exponent)
            });
            let power = |levels: &[f32; 6]| libm::sqrtf(levels.iter().map(|level| level * level).sum::<f32>());
            let normal = power(&jingle.levels) / power(&tilted) * jingle.gain * weight * mix;
            let per_second = RATE_MIN * libm::powf(RATE_SPAN, layer.density.clamp(0.0, 1.0)) * jingle.rate;
            let strokes = layer.rate.max(0.1);
            let damp = libm::powf(METAL_FLOOR, 1.0 - metal);
            let overlap = 1.0 + per_second * layer.ring.max(0.0) * jingle.ring * damp / 6.91;
            let fade = RUSTLE_DECAY * layer.ring.max(0.0) / 0.3;
            LayerShape {
                sounding: weight > 0.0,
                // the head and the frame follow the strokes of the layers by their levels
                share: if total > 0.0 {level / total} else if slot == 0 {1.0} else {0.0},
                gesture: layer.gesture,
                period: ((sample_rate / strokes) as u32).max(1),
                pulse_decay: libm::expf(-strokes / (STROKE_FADE * sample_rate)),
                swirl: core::f32::consts::TAU * strokes / sample_rate,
                levels: tilted.map(|level| level * normal),
                rate: per_second / sample_rate,
                collision: libm::powf(overlap, -PILE_UP),
                click: CLICK_GAIN * layer.click.clamp(0.0, 1.0) * 2.0 * jingle.click * weight,
                tap: FRAME_TAP * weight / (total.max(1.0) * libm::sqrtf(1.0 + per_second * FRAME_RINGS[0])),
                rustle: jingle.rustle * weight * mix * RUSTLE_GAIN * libm::powf(1.0 + per_second * fade, -0.75),
                rustle_decay: libm::expf(-1.0 / (fade * sample_rate)),
                leaves: [RUSTLE_LOW * layer.tune, RUSTLE_HIGH * layer.tune * libm::exp2f((bright - 0.5) * 2.0)]
                    .map(|frequency| SvfCoefficients::new(frequency.min(sample_rate * 0.4), 0.707, sample_rate)),
                pans: PAN_SPOTS.map(|spot| {
                    let place = (layer.pan.clamp(-1.0, 1.0) + spot * width).clamp(-1.0, 1.0);
                    [1.0 - place, 1.0 + place]
                })
            }
        });
        let top = blend(params, |layer| layer.kind.jingle().top);
        let shape = Shape {
            layers,
            click_decay: libm::expf(-1.0 / (CLICK_DECAY * sample_rate)),
            rustle_rise: 1.0 - libm::expf(-1.0 / (RUSTLE_RISE * sample_rate)),
            spread: [libm::cosf(width * core::f32::consts::FRAC_PI_2),
                libm::sinf(width * core::f32::consts::FRAC_PI_2)],
            click: [CLICK_LOW.min(top * 0.5), top]
                .map(|frequency| SvfCoefficients::new(frequency.min(sample_rate * 0.4), 0.707, sample_rate)),
            slap: SvfCoefficients::new(SLAP_TOP.min(sample_rate * 0.4), 0.707, sample_rate),
            slap_decay: 1.0 / (SLAP_DECAY * sample_rate)
        };
        let volume = libm::powf(10.0, params.volume / 20.0) * OUTPUT_GAIN;
        self.voices.iter_mut().filter(|voice| voice.active).for_each(|voice| voice.tune(params, sample_rate));
        for index in 0..frames {
            let [left, right] = self.voices.iter_mut().filter(|voice| voice.active).map(|voice| voice.render(&shape))
                .fold([0.0, 0.0], |[left, right], [first, second]| [left + first, right + second]);
            write(index, left * volume, right * volume);
        }
    }

    pub fn is_silent(&self) -> bool {self.voices.iter().all(|voice| !voice.active)}

    voice_queries!(TambourineParams, RELEASE);
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;
    const KINDS: [Kind; 11] = [Kind::Brass, Kind::Steel, Kind::Muted, Kind::Seeds, Kind::Sleigh, Kind::Bronze,
        Kind::Wood, Kind::Beads, Kind::Leaves, Kind::Natural, Kind::Crisp];
    const GESTURES: [Gesture; 5] = [Gesture::Hit, Gesture::Shake, Gesture::Roll, Gesture::Swirl, Gesture::Triplet];

    // the first defaults, metal jingles without a frame, which the tests of the jingles keep
    fn base() -> TambourineParams {
        TambourineParams {head: 0.2, head_tune: 1.0, width: 0.0, frame: 0.0, layers: one(Kind::Brass),
            ..TambourineParams::default()}
    }

    // the first jingles of a Type, shaken as at first
    fn first(kind: Kind) -> Layer {
        Layer {kind, level: 1.0, tune: 1.0, ring: 0.3, bright: 0.5, metal: 1.0, spread: 0.07, click: 0.5,
            gesture: Gesture::Hit, rate: 8.0, density: 0.45, strike: 1.0, swell: 0.0, shake: 0.18, curve: 0.0,
            pan: 0.0, mute: false, solo: false}
    }

    // one Type in the first slot, the other slots silent
    fn one(kind: Kind) -> [Layer; SLOTS] {
        [first(kind), Layer::of(Kind::Leaves, 0.0), Layer::of(Kind::Wood, 0.0)]
    }

    // the params with the first layer changed
    fn edit<F: Fn(&mut Layer)>(params: TambourineParams, change: F) -> TambourineParams {
        let mut layers = params.layers;
        change(&mut layers[0]);
        TambourineParams {layers, ..params}
    }

    // the params with every layer shaken alike
    fn all<F: Fn(&mut Layer)>(params: TambourineParams, change: F) -> TambourineParams {
        let mut layers = params.layers;
        layers.iter_mut().for_each(|layer| change(layer));
        TambourineParams {layers, ..params}
    }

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
            let params = base();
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
        let bottom = Layer {kind: Kind::Brass, level: 1.0, tune: 0.0625, ring: 0.05, bright: 0.0, metal: 0.0, spread: 0.0,
            click: 0.0, gesture: Gesture::Hit, rate: 2.0, density: 0.0, strike: 0.0, swell: 0.0, shake: 0.01,
            curve: -1.0, pan: -1.0, mute: false, solo: false};
        let top = Layer {kind: Kind::Brass, level: 1.0, tune: 4.0, ring: 1.5, bright: 1.0, metal: 1.0, spread: 0.2,
            click: 1.0, gesture: Gesture::Hit, rate: 30.0, density: 1.0, strike: 1.0, swell: 0.2, shake: 2.0,
            curve: 1.0, pan: 1.0, mute: false, solo: false};
        let low = TambourineParams {head: 0.0, volume: -36.0, velocity: 0.0, play: Play::Mono, head_tune: 0.25,
            width: 0.0, frame: 0.0, layers: [bottom, Layer {level: 0.0, ..bottom}, Layer {level: 0.0, ..bottom}],
            ..base()};
        let high = TambourineParams {head: 1.0, volume: 0.0, velocity: 1.0, play: Play::Poly, head_tune: 8.0,
            width: 1.0, frame: 1.0, layers: [top; SLOTS], ..base()};
        for kind in KINDS {
            for gesture in GESTURES {
                for params in [low, high, base(), TambourineParams::default()] {
                    let params = all(params, |layer| (layer.kind, layer.gesture) = (kind, gesture));
                    let samples = render(&mut Tambourine::new(RATE), &params, 2.0);
                    assert!(samples.iter().all(|value| value.is_finite() && value.abs() < 4.0), "{kind:?} {gesture:?}");
                }
            }
        }
    }

    #[test]
    fn every_type_and_gesture_is_loud_enough() {
        for kind in KINDS {
            for gesture in GESTURES {
                let params = all(TambourineParams {layers: one(kind), ..base()},
                    |layer| (layer.gesture, layer.shake) = (gesture, 0.5));
                let samples = render(&mut Tambourine::new(RATE), &params, 0.6);
                let peak = samples.iter().fold(0.0f32, |peak, value| peak.max(value.abs()));
                let level = window(&samples, 0.0, 300.0);
                assert!(peak > 0.15 && peak < 2.0, "{kind:?} {gesture:?} peak {peak}");
                assert!(level > 0.01, "{kind:?} {gesture:?} rms {level}");
            }
        }
    }

    #[test]
    fn seeds_rattle_without_ringing() {
        let params = all(TambourineParams {head: 0.0, ..base()}, |layer| layer.shake = 0.05);
        let tail = |kind| {
            let params = edit(params, |layer| (layer.kind, layer.click) = (kind, 0.0));
            let samples = render(&mut Tambourine::new(RATE), &params, 0.6);
            window(&samples, 300.0, 50.0) / window(&samples, 0.0, 50.0)
        };
        assert!(tail(Kind::Seeds) < tail(Kind::Brass) * 0.1);
        assert!(tail(Kind::Muted) < tail(Kind::Brass) * 0.5);
    }

    #[test]
    fn a_roll_keeps_striking_and_a_shake_strikes_twice() {
        let params = all(TambourineParams {head: 0.0, ..base()}, |layer| (layer.shake, layer.rate) = (1.0, 8.0));
        let roll = render(&mut Tambourine::new(RATE), &all(params, |layer| layer.gesture = Gesture::Roll), 0.8);
        let shake = render(&mut Tambourine::new(RATE), &all(params, |layer| layer.gesture = Gesture::Shake), 0.8);
        // the third stroke of the roll at 250 ms, the shake has stopped after two
        assert!(window(&roll, 250.0, 20.0) > window(&roll, 230.0, 15.0) * 1.5);
        assert!(window(&roll, 250.0, 20.0) > window(&shake, 250.0, 20.0) * 2.0);
        assert!(window(&shake, 125.0, 20.0) > window(&shake, 105.0, 15.0) * 1.5);
    }

    #[test]
    fn a_swirl_starts_softly() {
        let params = base();
        let samples = render(&mut Tambourine::new(RATE), &params, 0.2);
        let swirl = render(&mut Tambourine::new(RATE), &all(params, |layer| layer.gesture = Gesture::Swirl), 0.2);
        assert!(window(&samples, 0.0, 5.0) > window(&swirl, 0.0, 5.0) * 1.5, "a swirl starts softly");
    }

    // geometric over arithmetic mean of a Hann windowed spectrum: 1 for white noise, near 0 for partials
    fn flatness(samples: &[f32]) -> f32 {
        let size = 1024;
        let (mut logs, mut sum) = (0.0f64, 0.0f64);
        let bins = 8..size / 2;
        for bin in bins.clone() {
            let (mut real, mut imaginary) = (0.0f64, 0.0f64);
            for (index, value) in samples[..size].iter().enumerate() {
                let hann = 0.5 - 0.5 * (core::f64::consts::TAU * index as f64 / size as f64).cos();
                let phase = core::f64::consts::TAU * (bin * index) as f64 / size as f64;
                real += *value as f64 * hann * phase.cos();
                imaginary -= *value as f64 * hann * phase.sin();
            }
            let power = real * real + imaginary * imaginary + 1e-20;
            logs += power.ln();
            sum += power;
        }
        let count = bins.len() as f64;
        ((logs / count).exp() / (sum / count)) as f32
    }

    #[test]
    fn no_type_hisses() {
        for kind in KINDS {
            // the shortest Ring hissed (0.12 to 0.21) and so did Seeds and Muted at any Ring (0.3 and 0.05)
            for ring in [0.05, 0.3] {
                let params = all(TambourineParams {head: 0.0, ..base()}, |layer| layer.shake = 0.5);
                let params = edit(params, |layer| (layer.kind, layer.ring) = (kind, ring));
                let samples = render(&mut Tambourine::new(RATE), &params, 0.3);
                let flat = flatness(&samples[6000..]);
                assert!(flat < 0.06, "{kind:?} at Ring {ring} flatness {flat}");
            }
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
        let short = render(&mut Tambourine::new(RATE), &base(), 0.6);
        let long = render(&mut Tambourine::new(RATE),
            &all(base(), |layer| layer.shake = 0.6), 0.6);
        assert!(window(&long, 300.0, 50.0) > window(&short, 300.0, 50.0) * 10.0);
    }

    #[test]
    fn swell_builds_up_instead_of_striking() {
        let params = all(TambourineParams {head: 0.0, ..base()}, |layer| (layer.swell, layer.shake) = (0.08, 0.3));
        let samples = render(&mut Tambourine::new(RATE), &params, 0.3);
        assert!(window(&samples, 70.0, 10.0) > window(&samples, 0.0, 10.0) * 2.0);
    }

    #[test]
    fn tune_moves_the_jingles_up() {
        let centroid = |samples: &[f32]| {
            let changes = samples.windows(2).filter(|pair| (pair[0] < 0.0) != (pair[1] < 0.0)).count();
            changes as f32 / samples.len() as f32
        };
        let params = edit(TambourineParams {head: 0.0, ..base()}, |layer| layer.bright = 0.0);
        let low = render(&mut Tambourine::new(RATE), &params, 0.2);
        let high = render(&mut Tambourine::new(RATE), &edit(params, |layer| layer.tune = 1.5), 0.2);
        assert!(centroid(&high) > centroid(&low) * 1.2);
    }

    #[test]
    fn every_hit_has_its_own_collisions() {
        let params = base();
        let mut tambourine = Tambourine::new(RATE);
        let first = render(&mut tambourine, &params, 0.3);
        let second = render(&mut tambourine, &params, 0.3);
        assert_ne!(first, second);
        assert_eq!(first, render(&mut Tambourine::new(RATE), &params, 0.3), "a fresh engine repeats exactly");
    }

    #[test]
    fn a_triplet_strikes_three_times() {
        let params = all(TambourineParams {head: 0.0, ..base()}, |layer| (layer.shake, layer.rate) = (1.0, 8.0));
        let triplet = render(&mut Tambourine::new(RATE), &all(params, |layer| layer.gesture = Gesture::Triplet), 0.8);
        let roll = render(&mut Tambourine::new(RATE), &all(params, |layer| layer.gesture = Gesture::Roll), 0.8);
        assert!(window(&triplet, 250.0, 20.0) > window(&triplet, 230.0, 15.0) * 1.5, "a third stroke at 250 ms");
        assert!(window(&roll, 375.0, 20.0) > window(&triplet, 375.0, 20.0) * 2.0, "but no fourth");
    }

    #[test]
    fn every_type_sits_near_brass() {
        let level = |kind: Kind| {
            let samples = render(&mut Tambourine::new(RATE), &TambourineParams {layers: one(kind), ..base()}, 0.3);
            window(&samples, 0.0, 100.0)
        };
        let brass = level(Kind::Brass);
        for kind in KINDS {
            let ratio = level(kind) / brass;
            assert!(ratio > 0.4 && ratio < 2.5, "{kind:?} {ratio}");
        }
    }

    #[test]
    fn leaves_rustle_softer_than_brass() {
        let params = TambourineParams {head: 0.0, ..base()};
        let hit = |kind| render(&mut Tambourine::new(RATE), &TambourineParams {layers: one(kind), ..params}, 0.1);
        let crest = |samples: &[f32]| samples.iter().fold(0.0f32, |peak, value| peak.max(value.abs())) / rms(samples);
        assert!(crest(&hit(Kind::Leaves)) < crest(&hit(Kind::Brass)) * 0.85, "no sharp spikes");
        let first = |kind| {
            let samples = hit(kind);
            window(&samples, 0.0, 2.0) / window(&samples, 0.0, 100.0)
        };
        assert!(first(Kind::Leaves) < first(Kind::Brass), "a softer strike against the rustle");
    }

    #[test]
    fn full_density_thickens_the_shake() {
        let shake = |density| {
            let params = TambourineParams {head: 0.0, frame: 0.0, ..base()};
            let params = all(params, |layer| (layer.density, layer.shake) = (density, 1.0));
            let params = edit(params, |layer| layer.click = 0.0);
            render(&mut Tambourine::new(RATE), &params, 0.4)[4800..9600].to_vec()
        };
        let (sparse, default, full) = (shake(0.0), shake(0.45), shake(1.0));
        assert!(rms(&full) > rms(&default) * 1.4 && rms(&default) > rms(&sparse) * 1.4);
    }

    #[test]
    fn the_frame_knocks_in_wood() {
        // the jingles silent, only the frame's knock is left
        let params = edit(TambourineParams {head: 0.0, ..base()}, |layer| (layer.level, layer.strike) = (0.0, 0.0));
        let silent = render(&mut Tambourine::new(RATE), &TambourineParams {frame: 0.0, ..params}, 0.1);
        assert!(rms(&silent) < 0.0001, "nothing but the frame sounds");
        let wood = render(&mut Tambourine::new(RATE), &TambourineParams {frame: 1.0, ..params}, 0.2);
        assert!(window(&wood, 0.0, 20.0) > 0.01, "the strike knocks the frame");
        assert!(window(&wood, 150.0, 20.0) < window(&wood, 0.0, 20.0) * 0.01, "and it dies fast like wood");
        let crossings = wood[..4800].windows(2).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count();
        assert!(crossings > 25 && crossings < 120, "a knock between 250 Hz and 1.2 kHz, {crossings} in 100 ms");
    }

    #[test]
    fn leaves_layered_fill_in_between_the_jingles() {
        let layered = |level: f32| {
            let params = TambourineParams {layers: [first(Kind::Natural), Layer {level, ..first(Kind::Leaves)},
                Layer::of(Kind::Wood, 0.0)], head: 0.0, ..base()};
            let params = all(params, |layer| layer.shake = 0.5);
            render(&mut Tambourine::new(RATE), &params, 0.3)
        };
        let (bare, leaves) = (layered(0.0), layered(1.0));
        assert!(flatness(&leaves[2400..]) > flatness(&bare[2400..]) * 2.0, "flatter with leaves");
        assert!(window(&leaves, 250.0, 40.0) < window(&leaves, 0.0, 40.0) * 0.05, "and the rustle stops early");
        let params = TambourineParams {layers: [first(Kind::Brass), first(Kind::Leaves), Layer::of(Kind::Wood, 0.0)],
            width: 0.0, ..base()};
        let mut tambourine = Tambourine::new(RATE);
        tambourine.note_on(1, 1.0, 0.0, &params);
        let (mut left, mut right) = (vec![0.0; 9600], vec![0.0; 9600]);
        tambourine.process_stereo(&params, &mut left, &mut right);
        assert_eq!(left, right, "no Width, the rustle is the same on both sides");
    }

    #[test]
    fn layers_alike_add_up_instead_of_cancelling() {
        let level = |layers: [Layer; SLOTS]| {
            let params = all(TambourineParams {layers, head: 0.0, ..base()}, |layer| layer.shake = 0.5);
            let samples = render(&mut Tambourine::new(RATE), &params, 0.4);
            window(&samples, 20.0, 300.0)
        };
        let alone = level(one(Kind::Natural));
        let twice = level([first(Kind::Natural), first(Kind::Natural), Layer::of(Kind::Wood, 0.0)]);
        assert!(twice > alone * 0.8 && twice < alone * 1.25, "{alone} {twice}");
    }

    #[test]
    fn every_layer_has_its_own_gesture() {
        let hit = TambourineParams {layers: [first(Kind::Brass), first(Kind::Brass), Layer::of(Kind::Wood, 0.0)],
            head: 0.0, ..base()};
        let mut layers = hit.layers;
        (layers[1].gesture, layers[1].shake, layers[1].rate) = (Gesture::Roll, 1.0, 8.0);
        let rolled = TambourineParams {layers, ..hit};
        let hit = render(&mut Tambourine::new(RATE), &hit, 0.4);
        let rolled = render(&mut Tambourine::new(RATE), &rolled, 0.4);
        assert!(window(&rolled, 250.0, 20.0) > window(&hit, 250.0, 20.0) * 3.0, "the second layer still rolls");
    }

    #[test]
    fn mute_and_solo_isolate_a_layer() {
        let both = TambourineParams {layers: [first(Kind::Brass), first(Kind::Leaves), Layer::of(Kind::Wood, 0.0)],
            head: 0.0, ..base()};
        let alone = |layers: [Layer; SLOTS]| render(&mut Tambourine::new(RATE), &TambourineParams {layers, ..both}, 0.3);
        let mut muted = both.layers;
        muted[1].mute = true;
        let mut soloed = both.layers;
        soloed[0].solo = true;
        assert_eq!(alone(muted), alone(soloed), "muting Leaves is soloing Brass");
        let mut silent = both.layers;
        silent[1].level = 0.0;
        let quiet = alone(muted);
        assert!(rms(&quiet) > 0.01 && rms(&quiet) < rms(&alone(silent)), "the Brass keeps its share of the mix");
    }

    #[test]
    fn silent_slots_change_nothing() {
        let params = base();
        let other = TambourineParams {layers: [first(Kind::Brass), Layer {level: 0.0, ..first(Kind::Crisp)},
            Layer::of(Kind::Seeds, 0.0)], ..params};
        assert_eq!(render(&mut Tambourine::new(RATE), &params, 0.3), render(&mut Tambourine::new(RATE), &other, 0.3));
    }

    #[test]
    fn less_metal_rings_shorter() {
        let tail = |metal: f32| {
            let params = TambourineParams {layers: one(Kind::Natural), head: 0.0, ..base()};
            let params = all(params, |layer| layer.density = 0.0);
            let params = edit(params, |layer| (layer.metal, layer.click) = (metal, 0.0));
            let samples = render(&mut Tambourine::new(RATE), &params, 0.3);
            window(&samples, 100.0, 50.0) / window(&samples, 0.0, 20.0)
        };
        assert!(tail(0.0) < tail(1.0) * 0.1);
    }

    #[test]
    fn the_editor_names_the_notes_of_these_partials() {
        let editor = include_str!("../../../device-opendrum-tambourine/editor/OpenDrumTambourineEditor.tsx");
        let numbers = |prefix: &str| -> std::vec::Vec<f32> {
            let start = editor.find(prefix).expect(prefix) + prefix.len();
            let end = start + editor[start..].find(|c: char| c == ']' || c == '\n').unwrap();
            editor[start..end].split(',').map(|text| text.trim().parse::<f32>().unwrap()).collect()
        };
        let lowest: std::vec::Vec<f32> = JINGLES.iter().enumerate()
            .map(|(index, jingle)| if index == Kind::Leaves as usize {RUSTLE_LOW} else {jingle.partials[0]}).collect();
        assert_eq!(numbers("const TypeHertz = ["), lowest);
        assert_eq!(numbers("const HeadHertz = "), [HEAD_MODES[0]]);
    }

    #[test]
    fn head_tune_lowers_the_skin() {
        let skin = |head_tune: f32| {
            let params = TambourineParams {head: 1.0, head_tune, ..base()};
            let params = all(params, |layer| (layer.strike, layer.density) = (0.0, 0.0));
            let params = edit(params, |layer| layer.level = 0.0);
            let samples = render(&mut Tambourine::new(RATE), &params, 0.1);
            samples.windows(2).filter(|pair| (pair[0] < 0.0) != (pair[1] < 0.0)).count()
        };
        assert!(skin(0.5) * 3 < skin(1.0) * 2);
    }

    #[test]
    fn pan_moves_a_layer_to_its_side() {
        let render_stereo = |pan: f32| {
            let params = TambourineParams {width: 0.0, head: 0.0, frame: 0.0, ..edit(base(), |layer| layer.pan = pan)};
            let params = TambourineParams {layers: [params.layers[0], Layer {level: 0.0, ..params.layers[1]},
                Layer {level: 0.0, ..params.layers[2]}], ..params};
            let mut tambourine = Tambourine::new(RATE);
            tambourine.note_on(1, 1.0, 0.0, &params);
            let (mut left, mut right) = (vec![0.0; 14_400], vec![0.0; 14_400]);
            tambourine.process_stereo(&params, &mut left, &mut right);
            (rms(&left), rms(&right))
        };
        let (left, right) = render_stereo(0.0);
        assert!((left - right).abs() < left * 0.01, "centred");
        let (left, right) = render_stereo(-1.0);
        assert!(right < left * 0.05, "hard left, {left} {right}");
        let (left, right) = render_stereo(0.5);
        assert!(right > left * 2.0 && left > right * 0.2, "half right, {left} {right}");
    }

    #[test]
    fn width_spreads_the_jingles_and_keeps_the_mono_sum() {
        let render_stereo = |width: f32| {
            let params = TambourineParams {width, head: 0.0, ..base()};
            let mut tambourine = Tambourine::new(RATE);
            tambourine.note_on(1, 1.0, 0.0, &params);
            let (mut left, mut right) = (vec![0.0; 14_400], vec![0.0; 14_400]);
            tambourine.process_stereo(&params, &mut left, &mut right);
            (left, right)
        };
        let (left, right) = render_stereo(0.0);
        assert_eq!(left, right, "no Width, both sides the same");
        let (left, right) = render_stereo(1.0);
        let difference: Vec<f32> = left.iter().zip(right.iter()).map(|(first, second)| first - second).collect();
        assert!(rms(&difference) > rms(&left) * 0.3, "full Width, the sides differ");
        let sum: Vec<f32> = left.iter().zip(right.iter()).map(|(first, second)| (first + second) * 0.5).collect();
        let (centre, _) = render_stereo(0.0);
        let error: Vec<f32> = sum.iter().zip(centre.iter()).map(|(first, second)| first - second).collect();
        assert!(rms(&error) < rms(&centre) * 0.001, "the mono sum stays");
    }
}
