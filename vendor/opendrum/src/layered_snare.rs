//! Layered Snare: a layered snare. Up to three layers, each a body of its own Type (the modes of a snare head and shell,
//! a frame drum, a cajon, a wood block, a plank, a steel pipe, a trash can, a metal sheet, a bucket, an 808 or a
//! 909 circuit, or plain noise) with its own tune, decay, strike, position, ring, damping and pitch bend, plus snare
//! wires, a stick snap and a rim. Each layer's pre-attack leads into the hit (the layer itself reversed, a riser, a
//! suck, a flam or a ruff), every layer hits after the longest of them, then Punch, Room, Drive and Clip shape the whole stack.

use dsp::noise::WhiteNoise;
use dsp::svf::{Svf, SvfCoefficients};
use dsp::RENDER_QUANTUM;
use crate::common::{Click, ClickShape, Clipper, Cut, Drive, Play, CLICK_LENGTH};

pub const VOICES: usize = 8;
pub const SLOTS: usize = 3;
const MODES: usize = 8;
const RIMS: usize = 3;
const OSCILLATORS: usize = MODES + RIMS;

/// What a layer's body is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Maple, Brass, Steel, Piccolo, Field, Deep, Cajon, Frame, Block, Plank, Pipe, Trash, Sheet, Bucket, Eight, Nine,
    Noise
}

pub const KINDS: usize = 17;

impl Kind {
    pub fn of(value: f32) -> Self {
        match value as i32 {
            1 => Kind::Brass, 2 => Kind::Steel, 3 => Kind::Piccolo, 4 => Kind::Field, 5 => Kind::Deep,
            6 => Kind::Cajon, 7 => Kind::Frame, 8 => Kind::Block, 9 => Kind::Plank, 10 => Kind::Pipe,
            11 => Kind::Trash, 12 => Kind::Sheet, 13 => Kind::Bucket, 14 => Kind::Eight, 15 => Kind::Nine,
            16 => Kind::Noise, _ => Kind::Maple
        }
    }

    fn body(self) -> &'static Body {&BODIES[self as usize]}

    /// The lowest mode at Tune 1 in Hz.
    pub fn hertz(self) -> f32 {self.body().hertz}
}

/// What leads into a layer's hit. Every kind but Off moves the hits Length after the note, the longest one counts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Pre {#[default] Off, Reverse, Riser, Suck, Flam, Ruff}

impl Pre {
    pub fn of(value: f32) -> Self {
        match value as i32 {
            1 => Pre::Reverse, 2 => Pre::Riser, 3 => Pre::Suck, 4 => Pre::Flam, 5 => Pre::Ruff, _ => Pre::Off
        }
    }
}

/// The colour of a layer's noise.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Noise {#[default] White, Pink, Brown, Crackle, Metal, Digital}

impl Noise {
    pub fn of(value: f32) -> Self {
        match value as i32 {
            1 => Noise::Pink, 2 => Noise::Brown, 3 => Noise::Crackle, 4 => Noise::Metal, 5 => Noise::Digital, _ => Noise::White
        }
    }
}

// the 808's six square oscillators of its cymbal as ratios over the highest, under the noise's Pitch
const METAL_RATIOS: [f32; 6] = [0.257, 0.381, 0.462, 0.653, 0.675, 1.0];
// a crackle fires this often per sample
const CRACKLE_CHANCE: f32 = 0.02;
// the noise band's Q at Width 1 and how many octaves narrower Width 0 makes it
const NOISE_Q: f32 = 0.5;
const NOISE_NARROW: f32 = 5.0;
// the band's level stays put over Pitch and Width against this centre
const NOISE_REFERENCE: f32 = 3000.0;
const NOISE_REFERENCE_Q: f32 = 2.0;
const NOISE_KNOB: f32 = 1.2;
// each colour's level, alike in the band around the reference
const NOISE_GAINS: [f32; 6] = [1.7, 2.0, 9.0, 2.2, 0.85, 2.0];

// Align compares the layers over this many seconds after the hit, at most this many frames
const ALIGN: f32 = 0.02;
const ALIGN_FRAMES: usize = 1024;
// the Sync choices in beats, 0 is free (Length in ms)
const SYNC_BEATS: [f32; 8] = [0.0, 0.0625, 0.125, 0.25, 0.5, 1.0, 2.0, 4.0];

// the lowest mode in Hz, the modes as ratios over it, their levels and scales of Decay, where they sound (0 struck
// at the centre, 1 at the edge), the level of the body's own noise and the output
struct Body {
    hertz: f32,
    ratios: [f32; MODES],
    levels: [f32; MODES],
    decays: [f32; MODES],
    edge: [f32; MODES],
    noise: f32,
    gain: f32
}

// a circular head's modes (Bessel zeros over the lowest), and where each is strongest
const HEAD: [f32; MODES] = [1.0, 1.59, 2.14, 2.30, 2.65, 2.92, 3.16, 3.50];
const HEAD_EDGE: [f32; MODES] = [0.0, 0.8, 0.9, 0.2, 1.0, 0.8, 1.0, 0.8];
const EVEN: [f32; MODES] = [0.5; MODES];
const BAR_EDGE: [f32; MODES] = [0.3, 0.7, 0.9, 1.0, 0.4, 0.7, 0.9, 1.0];

const BODIES: [Body; KINDS] = [
    // maple shell, a warm wooden snare
    Body {hertz: 185.0, ratios: HEAD, levels: [1.0, 0.75, 0.55, 0.45, 0.35, 0.25, 0.18, 0.12],
        decays: [1.0, 0.6, 0.45, 0.5, 0.35, 0.3, 0.25, 0.2], edge: HEAD_EDGE, noise: 0.0, gain: 1.0},
    // brass shell, its own two rings over the head
    Body {hertz: 200.0, ratios: [1.0, 1.59, 2.14, 2.30, 2.65, 2.92, 4.42, 6.15],
        levels: [1.0, 0.7, 0.5, 0.4, 0.3, 0.2, 0.3, 0.22], decays: [1.0, 0.6, 0.45, 0.5, 0.35, 0.3, 1.8, 1.5],
        edge: [0.0, 0.8, 0.9, 0.2, 1.0, 0.8, 0.5, 0.5], noise: 0.0, gain: 1.0},
    // steel shell, brighter and longer rings
    Body {hertz: 215.0, ratios: [1.0, 1.59, 2.14, 2.30, 2.65, 2.92, 5.1, 7.35],
        levels: [1.0, 0.65, 0.5, 0.4, 0.3, 0.22, 0.35, 0.25], decays: [0.9, 0.55, 0.4, 0.45, 0.3, 0.25, 1.6, 1.3],
        edge: [0.0, 0.8, 0.9, 0.2, 1.0, 0.8, 0.5, 0.5], noise: 0.0, gain: 1.0},
    // piccolo, a shallow, tight and high snare
    Body {hertz: 330.0, ratios: HEAD, levels: [1.0, 0.85, 0.7, 0.5, 0.45, 0.35, 0.3, 0.2],
        decays: [0.7, 0.5, 0.4, 0.4, 0.3, 0.25, 0.2, 0.18], edge: HEAD_EDGE, noise: 0.0, gain: 1.0},
    // field drum, deep and loose
    Body {hertz: 140.0, ratios: HEAD, levels: [1.0, 0.6, 0.5, 0.5, 0.3, 0.25, 0.2, 0.15],
        decays: [1.3, 0.8, 0.6, 0.7, 0.5, 0.4, 0.35, 0.3], edge: HEAD_EDGE, noise: 0.0, gain: 1.0},
    // a deep rock snare, fat and low
    Body {hertz: 125.0, ratios: HEAD, levels: [1.0, 0.55, 0.4, 0.35, 0.25, 0.18, 0.12, 0.08],
        decays: [1.4, 0.7, 0.5, 0.55, 0.4, 0.3, 0.25, 0.2], edge: HEAD_EDGE, noise: 0.0, gain: 1.0},
    // cajon, the box's bass at the centre and the front plate's slap at the edge
    Body {hertz: 95.0, ratios: [1.0, 2.62, 3.41, 4.18, 5.6, 6.93, 8.5, 10.3],
        levels: [1.0, 0.5, 0.45, 0.4, 0.35, 0.3, 0.22, 0.15], decays: [1.0, 0.25, 0.2, 0.18, 0.15, 0.12, 0.1, 0.08],
        edge: [0.0, 0.9, 0.9, 0.9, 1.0, 1.0, 1.0, 1.0], noise: 0.0, gain: 1.5},
    // frame drum, a wide skin that rings
    Body {hertz: 110.0, ratios: HEAD, levels: [1.0, 0.7, 0.6, 0.45, 0.4, 0.3, 0.25, 0.2],
        decays: [1.5, 1.1, 0.9, 0.9, 0.7, 0.6, 0.5, 0.45], edge: HEAD_EDGE, noise: 0.0, gain: 1.0},
    // wood block, a hollow bar of hard wood
    Body {hertz: 780.0, ratios: [1.0, 2.76, 5.40, 8.93, 1.0, 1.0, 1.0, 1.0], levels: [1.0, 0.45, 0.25, 0.12, 0.0, 0.0, 0.0, 0.0],
        decays: [0.3, 0.18, 0.1, 0.06, 0.1, 0.1, 0.1, 0.1], edge: BAR_EDGE, noise: 0.0, gain: 2.2},
    // a plank, a dense and dry knock
    Body {hertz: 240.0, ratios: [1.0, 1.73, 2.41, 3.12, 3.9, 4.8, 5.7, 6.9], levels: [1.0, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2],
        decays: [0.25, 0.2, 0.17, 0.14, 0.12, 0.1, 0.08, 0.07], edge: BAR_EDGE, noise: 0.0, gain: 1.2},
    // steel pipe, a free bar's modes in close pairs that beat
    Body {hertz: 410.0, ratios: [1.0, 1.004, 2.756, 2.77, 5.404, 5.43, 8.933, 13.34],
        levels: [1.0, 0.7, 0.6, 0.4, 0.4, 0.25, 0.25, 0.15], decays: [3.0, 2.8, 2.2, 2.0, 1.5, 1.4, 1.1, 0.8],
        edge: BAR_EDGE, noise: 0.0, gain: 1.0},
    // trash can, dense metal that rattles
    Body {hertz: 290.0, ratios: [1.0, 1.37, 1.81, 2.27, 2.89, 3.51, 4.33, 5.27],
        levels: [0.8, 1.0, 0.9, 0.8, 0.7, 0.6, 0.5, 0.4], decays: [0.6, 0.55, 0.5, 0.45, 0.4, 0.35, 0.3, 0.25],
        edge: EVEN, noise: 0.3, gain: 0.75},
    // a metal sheet, a long thin shimmer
    Body {hertz: 160.0, ratios: [1.0, 1.48, 2.1, 2.67, 3.43, 4.2, 5.31, 6.6],
        levels: [0.7, 0.9, 1.0, 0.9, 0.8, 0.7, 0.6, 0.5], decays: [2.0, 1.8, 1.6, 1.4, 1.2, 1.0, 0.9, 0.8],
        edge: EVEN, noise: 0.12, gain: 0.6},
    // a plastic bucket, a short hollow thud
    Body {hertz: 160.0, ratios: [1.0, 1.52, 2.05, 2.6, 3.2, 3.9, 4.7, 5.6], levels: [1.0, 0.5, 0.35, 0.25, 0.2, 0.15, 0.1, 0.08],
        decays: [0.35, 0.2, 0.15, 0.12, 0.1, 0.08, 0.07, 0.06], edge: HEAD_EDGE, noise: 0.03, gain: 1.6},
    // the 808's two bridged-T oscillators
    Body {hertz: 238.0, ratios: [1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0], levels: [1.0, 0.55, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        decays: [1.0, 0.55, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0], edge: EVEN, noise: 0.0, gain: 2.0},
    // the 909's two oscillators
    Body {hertz: 180.0, ratios: [1.0, 1.83, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0], levels: [1.0, 0.7, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        decays: [1.0, 0.7, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0], edge: EVEN, noise: 0.0, gain: 1.8},
    // noise alone, a burst to layer
    Body {hertz: 1000.0, ratios: [1.0; MODES], levels: [0.0; MODES], decays: [1.0; MODES], edge: EVEN, noise: 1.0, gain: 1.4}
];

// the metal hoop a rimshot rings, in Hz, levels and seconds
const RIM_HERTZ: [f32; RIMS] = [1150.0, 1870.0, 2760.0];
const RIM_LEVELS: [f32; RIMS] = [1.0, 0.7, 0.5];
const RIM_RINGS: [f32; RIMS] = [0.12, 0.08, 0.05];
const RIM_GAIN: f32 = 0.35;
// a mode rings at least this many periods
const MIN_CYCLES: f32 = 8.0;
// the pitch bend falls in this many seconds to a third
const BEND_TIME: f32 = 0.035;
// a mode is retuned this often while the pitch bends
const RETUNE: u32 = 16;
const MODE_GAIN: f32 = 0.5;
// the wires' band centre at Wire Tone 0 and its span in octaves, the band's width either side
const WIRE_LOW: f32 = 1800.0;
const WIRE_OCTAVES: f32 = 2.5;
const WIRE_SPAN: f32 = 1.8;
const WIRE_GAIN: f32 = 0.9;
// loose wires answer the head this late
const WIRE_LAG: f32 = 0.004;
const NOISE_GAIN: f32 = 0.7;
const SNAP_GAIN: f32 = 0.6;
const SNAP_LOW: f32 = 1500.0;
// a stick against the rim pushes the strike this far to the edge and adds this much snap
const RIM_EDGE: f32 = 0.5;
const RIM_SNAP: f32 = 0.6;
const STRIKE_LOW: f32 = 300.0;
const STRIKE_OCTAVES: f32 = 6.0;
// the pre-attack's low-pass at Tone 0 and its span in octaves, and the riser's sweep
const PRE_LOW: f32 = 400.0;
const PRE_OCTAVES: f32 = 5.5;
const RISER_FROM: f32 = 200.0;
const RISER_GAIN: f32 = 1.0;
const RISER_Q: f32 = 2.5;
const SUCK_GAIN: f32 = 0.6;
// the longest pre-attack in seconds
const PRE_MAX: f32 = 4.0;
// grace notes of a flam and a ruff, levels under Amount
const FLAM: f32 = 0.6;
const RUFF: [f32; 2] = [0.45, 0.6];
// the transient shaper's followers in seconds and how far Punch moves the gain
const PUNCH_FAST: [f32; 2] = [0.0005, 0.02];
const PUNCH_SLOW: [f32; 2] = [0.015, 0.08];
const PUNCH_POWER: f32 = 1.2;
// Punch only turns down, the tail (above 0) or the attack (below 0), so it never lifts a peak
const PUNCH_FLOOR: f32 = 0.1;
const CLIP_DRIVE: f32 = 18.0;
// the clipper's ceiling, under full scale like the other openDrum hits
const CLIP_CEILING: f32 = 0.75;
const DRIVE_DC_BLOCK: f32 = 30.0;
const DRIVE_BIAS_SNARE: f32 = 0.15;
// the room: comb lines and allpasses in ms at 48 kHz, the right side a little longer
const ROOM_COMBS: [f32; 4] = [17.3, 19.7, 22.1, 24.9];
const ROOM_ALLPASSES: [f32; 2] = [5.1, 1.7];
const ROOM_SPREAD: f32 = 0.5;
const ROOM_LINE: usize = 2048;
const ROOM_FEEDBACK: f32 = 0.8;
const ROOM_DAMP: f32 = 0.35;
const ROOM_GAIN: f32 = 0.35;
const OUTPUT_GAIN: f32 = 0.5;
const SILENT: f32 = 0.00003;
// in Gate a hit ends this fast when its note ends
const RELEASE: f32 = 0.004;

/// One layer of the stack: Tune as a frequency ratio, times in seconds, the pre-attack's Length in ms, Bend in
/// semitones, Pan and Curve -1 to 1, the rest 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub kind: Kind,
    pub level: f32,
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
    pub tune: f32,
    pub decay: f32,
    pub tone: f32,
    pub bend: f32,
    pub strike: f32,
    pub position: f32,
    pub ring: f32,
    pub damp: f32,
    pub wires: f32,
    pub wire_decay: f32,
    pub wire_tone: f32,
    pub tension: f32,
    pub snap: f32,
    pub rim: f32,
    pub delay: f32,
    pub noise: f32,
    pub noise_type: Noise,
    pub noise_pitch: f32,
    pub noise_width: f32,
    pub noise_decay: f32,
    pub pre: Pre,
    pub sync: f32,
    pub length: f32,
    pub amount: f32,
    pub pre_tone: f32,
    pub curve: f32,
    pub invert: bool
}

impl Layer {
    pub const fn of(kind: Kind, level: f32) -> Self {
        Self {kind, level, pan: 0.0, mute: false, solo: false, tune: 1.0, decay: 0.3, tone: 0.5, bend: 2.0,
            strike: 0.6, position: 0.4, ring: 0.5, damp: 0.3, wires: 0.6, wire_decay: 0.25, wire_tone: 0.45,
            tension: 0.6, snap: 0.4, rim: 0.0, delay: 0.0,
            noise: 0.0, noise_type: Noise::White, noise_pitch: 3000.0, noise_width: 0.6, noise_decay: 0.15,
            pre: Pre::Off, sync: 0.0, length: 250.0, amount: 0.7, pre_tone: 0.6, curve: 0.0, invert: false}
    }
}

/// Volume and Drive in dB, Punch and Curve -1 to 1, the rest 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct LayeredSnareParams {
    pub volume: f32,
    pub velocity: f32,
    pub play: Play,
    pub width: f32,
    pub align: bool,
    pub punch: f32,
    pub drive: f32,
    pub clip: f32,
    pub room: f32,
    pub layers: [Layer; SLOTS]
}

impl Default for LayeredSnareParams {
    fn default() -> Self {
        let body = Layer {wires: 0.7, ..Layer::of(Kind::Maple, 1.0)};
        let punch = Layer {decay: 0.18, bend: 7.0, wires: 0.0, snap: 0.2, position: 0.2, ..Layer::of(Kind::Nine, 0.5)};
        let crack = Layer {decay: 0.12, tone: 0.7, wires: 0.0, snap: 0.0, noise_pitch: 4500.0, noise_decay: 0.12,
            ..Layer::of(Kind::Noise, 0.35)};
        Self {volume: 0.0, velocity: 0.5, play: Play::Mono, width: 0.5, align: false, punch: 0.3, drive: 0.0, clip: 0.2, room: 0.15,
            layers: [body, punch, crack]}
    }
}

// a decaying sine as a rotating phasor: a strike adds a sine from phase 0, a radius above 1 lets it grow
#[derive(Clone, Copy, Default)]
struct Oscillator {
    re: f32,
    im: f32,
    cos: f32,
    sin: f32
}

impl Oscillator {
    fn tune(&mut self, hertz: f32, radius: f32, sample_rate: f32) {
        if hertz >= sample_rate * 0.45 || hertz <= 0.0 {
            (self.cos, self.sin) = (0.0, 0.0);
            return;
        }
        let omega = core::f32::consts::TAU * hertz / sample_rate;
        (self.cos, self.sin) = (radius * libm::cosf(omega), radius * libm::sinf(omega));
    }

    #[inline]
    fn next(&mut self) -> f32 {
        let re = self.re * self.cos - self.im * self.sin;
        self.im = self.re * self.sin + self.im * self.cos;
        self.re = re;
        self.im
    }

    fn amplitude(&self) -> f32 {self.re.abs() + self.im.abs()}
}

// the radius per sample that falls by 60 dB in `seconds`
fn radius(seconds: f32, sample_rate: f32) -> f32 {libm::expf(-6.91 / (seconds.max(0.001) * sample_rate))}

// one layer of a sounding voice
#[derive(Clone, Copy, Default)]
struct Sound {
    oscillators: [Oscillator; OSCILLATORS],
    bend: f32,
    wire: f32,
    wait: u32,
    body_noise: f32,
    noise: [WhiteNoise; 4],
    colour: [[f32; 3]; 2],
    held: [f32; 2],
    phases: [f32; 6],
    hold: f32,
    band_shape: SvfCoefficients,
    wires: [[Svf; 2]; 2],
    band: [Svf; 2],
    click: Click,
    clicked: u32,
    // the reverse runs between these samples, then the hit
    reverse_from: u32,
    hit_at: u32,
    graces: [u32; 2],
    reversing: bool,
    // this layer's pre-attack and its length in frames, it ends on the hit
    pre: Option<Pre>,
    pre_length: u32,
    random: WhiteNoise,
    sweep: [Svf; 2],
    sweep_shape: SvfCoefficients,
    tone: [Svf; 2],
    // the layer's polarity, 1 or -1
    sign: f32
}

#[derive(Clone, Copy, Default)]
struct Voice {
    active: bool,
    id: u32,
    age: u32,
    strength: f32,
    transpose: f32,
    elapsed: u32,
    scheduled: bool,
    // the longest pre-attack of the sounding layers, every layer hits this late
    lead: u32,
    sounds: [Sound; SLOTS],
    cut: Cut
}

// the per block values of one layer
#[derive(Clone, Copy, Default)]
struct Shape {
    sounding: bool,
    hertz: [f32; OSCILLATORS],
    levels: [f32; OSCILLATORS],
    rings: [f32; OSCILLATORS],
    radius: [f32; OSCILLATORS],
    bend: f32,
    bend_fall: f32,
    wire_level: f32,
    wire_fall: f32,
    wire_lag: u32,
    tension: f32,
    wire: [SvfCoefficients; 2],
    noise_level: f32,
    noise_fall: f32,
    noise_type: Noise,
    noise_pitch: f32,
    noise_q: f32,
    noise_decay: f32,
    snap: f32,
    click: ClickShape,
    gains: [f32; 2],
    delay: u32,
    wire_decay: f32,
    decay: f32,
    pre: Pre,
    sync: f32,
    length: f32,
    amount: f32,
    curve: f32,
    pre_top: f32,
    pre_tone: SvfCoefficients,
    rise: f32,
    suck: f32,
    invert: bool
}

impl Shape {
    fn of(layer: &Layer, weight: f32, sample_rate: f32) -> Self {
        let body = layer.kind.body();
        let lowest = body.hertz * layer.tune;
        let (tone, strike, damp) = (layer.tone.clamp(0.0, 1.0), layer.strike.clamp(0.0, 1.0), layer.damp.clamp(0.0, 1.0));
        let rim = layer.rim.clamp(0.0, 1.0);
        let position = layer.position.clamp(0.0, 1.0) + (1.0 - layer.position.clamp(0.0, 1.0)) * rim * RIM_EDGE;
        let hardness = STRIKE_LOW * libm::exp2f(strike * STRIKE_OCTAVES);
        let decay = layer.decay.max(0.005);
        let mut shape = Shape::default();
        for index in 0..MODES {
            let ratio = body.ratios[index];
            let hertz = lowest * ratio;
            let place = 1.0 + (position - 0.5) * 2.0 * (body.edge[index] - 0.5) * 1.6;
            let tilt = libm::powf(ratio, (tone - 0.5) * 2.0);
            let soft = 1.0 / (1.0 + (hertz / hardness) * (hertz / hardness));
            let ring = if index == 0 {1.0} else {layer.ring.clamp(0.0, 1.0) * 2.0};
            shape.hertz[index] = hertz;
            shape.levels[index] = body.levels[index] * place * tilt * soft * ring * body.gain * MODE_GAIN;
            let damping = if index == 0 {1.0 - damp * 0.4} else {1.0 / (1.0 + damp * 3.0 * (ratio - 1.0))};
            shape.rings[index] = (decay * body.decays[index] * damping).max(MIN_CYCLES / hertz.max(1.0));
        }
        for index in 0..RIMS {
            shape.hertz[MODES + index] = RIM_HERTZ[index];
            shape.levels[MODES + index] = RIM_LEVELS[index] * rim * RIM_GAIN;
            shape.rings[MODES + index] = RIM_RINGS[index];
        }
        shape.radius = shape.rings.map(|ring| radius(ring, sample_rate));
        let wire_tone = layer.wire_tone.clamp(0.0, 1.0);
        let tension = layer.tension.clamp(0.0, 1.0);
        let centre = WIRE_LOW * libm::exp2f(wire_tone * WIRE_OCTAVES);
        let nyquist = sample_rate * 0.45;
        shape.sounding = weight > 0.0;
        shape.bend = libm::exp2f(layer.bend.max(0.0) / 12.0) - 1.0;
        shape.bend_fall = libm::expf(-(RETUNE as f32) / (BEND_TIME * sample_rate));
        shape.wire_decay = layer.wire_decay.max(0.005);
        shape.decay = decay;
        shape.wire_level = layer.wires.clamp(0.0, 1.0) * WIRE_GAIN;
        shape.wire_fall = radius(shape.wire_decay, sample_rate);
        shape.wire_lag = ((1.0 - tension) * WIRE_LAG * sample_rate) as u32;
        shape.tension = tension;
        shape.wire = [(centre / WIRE_SPAN).min(nyquist), (centre * WIRE_SPAN * (1.0 + tension * 0.5)).min(nyquist)]
            .map(|hertz| SvfCoefficients::new(hertz, 0.9, sample_rate));
        shape.noise_type = layer.noise_type;
        shape.noise_pitch = layer.noise_pitch.clamp(20.0, 20000.0);
        shape.noise_q = NOISE_Q * libm::exp2f((1.0 - layer.noise_width.clamp(0.0, 1.0)) * NOISE_NARROW);
        let flat = libm::sqrtf(shape.noise_q / NOISE_REFERENCE_Q * NOISE_REFERENCE / shape.noise_pitch).min(8.0);
        shape.noise_level = (body.noise * body.gain * NOISE_GAIN + layer.noise.clamp(0.0, 1.0) * NOISE_KNOB) * flat;
        shape.noise_decay = layer.noise_decay.max(0.005);
        shape.noise_fall = radius(shape.noise_decay, sample_rate);
        shape.snap = (layer.snap.clamp(0.0, 1.0) + rim * RIM_SNAP) * SNAP_GAIN;
        shape.click = ClickShape::new(SNAP_LOW * libm::exp2f(strike * 3.0), sample_rate);
        let pan = layer.pan.clamp(-1.0, 1.0);
        shape.gains = [(1.0 - pan) * weight, (1.0 + pan) * weight];
        shape.delay = (layer.delay.clamp(0.0, 0.1) * sample_rate) as u32;
        let curve = layer.curve.clamp(-1.0, 1.0);
        (shape.pre, shape.sync, shape.length, shape.amount, shape.curve) =
            (layer.pre, layer.sync, layer.length, layer.amount.clamp(0.0, 1.0), curve);
        shape.pre_top = PRE_LOW * libm::exp2f(layer.pre_tone.clamp(0.0, 1.0) * PRE_OCTAVES);
        shape.pre_tone = SvfCoefficients::new(shape.pre_top.min(nyquist), 0.707, sample_rate);
        shape.rise = libm::exp2f(curve * 2.0 + 1.0);
        shape.suck = 0.5 * libm::exp2f(-curve * 1.5);
        shape.invert = layer.invert;
        shape
    }
}

impl Sound {
    fn retune(&mut self, shape: &Shape, scale: f32, sample_rate: f32) {
        let bend = 1.0 + self.bend;
        for (index, oscillator) in self.oscillators.iter_mut().enumerate() {
            let hertz = shape.hertz[index] * scale * if index < MODES {bend} else {1.0};
            let radius = if self.reversing {1.0 / shape.radius[index]} else {shape.radius[index]};
            oscillator.tune(hertz, radius, sample_rate);
        }
        let pitch = (shape.noise_pitch * scale).min(sample_rate * 0.45);
        self.band_shape = SvfCoefficients::new(pitch, shape.noise_q, sample_rate);
        self.hold = (shape.noise_pitch * scale / sample_rate).min(1.0);
    }

    // strikes every oscillator, the wires and the snap at `level`
    fn strike(&mut self, shape: &Shape, level: f32, bend: f32) {
        self.reversing = false;
        for (oscillator, amplitude) in self.oscillators.iter_mut().zip(shape.levels.iter()) {
            oscillator.re += amplitude * level;
        }
        self.bend = self.bend.max(shape.bend * bend);
        self.wire = self.wire.max(level);
        self.wait = shape.wire_lag;
        self.body_noise = self.body_noise.max(level);
        self.clicked = 1;
    }

    // the strike played backwards: every part starts where its fall would end after `samples` and grows to the hit
    fn reverse(&mut self, shape: &Shape, level: f32, samples: u32, sample_rate: f32, curve: f32) {
        self.reversing = true;
        let seconds = samples as f32 / sample_rate;
        let sharp = libm::exp2f(-curve * 1.5);
        for ((oscillator, amplitude), ring) in self.oscillators.iter_mut().zip(shape.levels.iter()).zip(shape.rings.iter()) {
            (oscillator.re, oscillator.im) = (amplitude * level * libm::expf(-6.91 * seconds / (ring * sharp)), 0.0);
        }
        self.bend = 0.0;
        self.wire = level * libm::expf(-6.91 * seconds / (shape.wire_decay * sharp));
        self.body_noise = level * libm::expf(-6.91 * seconds / (shape.noise_decay * sharp));
        self.wait = 0;
    }

    // both sides of the noise in its colour, the right one spread from the left by Width
    fn colour_noise(&mut self, kind: Noise, spread: &[f32; 2]) -> [f32; 2] {
        let whites = [self.noise[2].next(), self.noise[3].next()];
        let mut sides = [whites[0], whites[0] * spread[0] + whites[1] * spread[1]];
        match kind {
            Noise::White => {}
            Noise::Pink => for (side, value) in sides.iter_mut().enumerate() {
                let state = &mut self.colour[side];
                state[0] = 0.99765 * state[0] + *value * 0.099046;
                state[1] = 0.963 * state[1] + *value * 0.2965164;
                state[2] = 0.57 * state[2] + *value * 1.0526913;
                *value = (state[0] + state[1] + state[2] + *value * 0.1848) * 0.3;
            },
            Noise::Brown => for (side, value) in sides.iter_mut().enumerate() {
                let state = &mut self.colour[side];
                state[0] = (state[0] + *value * 0.02) / 1.02;
                *value = state[0] * 3.5;
            },
            Noise::Crackle => for value in sides.iter_mut() {
                let chance = (self.noise[2].next() + 1.0) * 0.5;
                *value = if chance < CRACKLE_CHANCE {value.signum() * 4.0} else {0.0};
            },
            Noise::Metal => {
                let mut sum = 0.0;
                for (phase, ratio) in self.phases.iter_mut().zip(METAL_RATIOS.iter()) {
                    let step = (self.hold * ratio).min(0.5);
                    *phase += step;
                    if *phase >= 1.0 {*phase -= 1.0;}
                    sum += crate::common::square(*phase, step.max(1e-6));
                }
                let metal = sum * 0.3;
                sides = [metal + whites[0] * 0.1, metal + whites[1] * 0.1 * spread[1]];
            }
            Noise::Digital => {
                self.phases[0] += self.hold;
                if self.phases[0] >= 1.0 {
                    self.phases[0] -= libm::floorf(self.phases[0]);
                    self.held = sides;
                }
                sides = self.held;
            }
        }
        let gain = NOISE_GAINS[kind as usize];
        [sides[0] * gain, sides[1] * gain]
    }

    fn quiet(&self) -> bool {
        self.wire < SILENT && self.body_noise < SILENT && self.clicked == 0
            && self.oscillators.iter().all(|oscillator| oscillator.amplitude() < SILENT)
    }
}

// a layer's body over the first ALIGN seconds of its hit, from its own oscillators, bend and delay
fn attack(shape: &Shape, scale: f32, sample_rate: f32, wave: &mut [f32; ALIGN_FRAMES]) {
    let mut sound = Sound::default();
    sound.strike(shape, 1.0, 1.0);
    sound.retune(shape, scale, sample_rate);
    let frames = ((ALIGN * sample_rate) as usize).min(ALIGN_FRAMES);
    let delay = shape.delay as usize;
    let gain = (shape.gains[0] + shape.gains[1]) * 0.5;
    for (index, value) in wave.iter_mut().enumerate() {
        if index < delay || index >= frames {
            *value = 0.0;
            continue;
        }
        if sound.bend > 0.0001 && (index - delay) % RETUNE as usize == 0 {
            sound.bend *= shape.bend_fall;
            sound.retune(shape, scale, sample_rate);
        }
        *value = sound.oscillators.iter_mut().map(Oscillator::next).sum::<f32>() * gain;
    }
}

// each layer's polarity: Invert, and with Align the louder layers first, each turned to add to the ones before it
fn polarities(shapes: &[Shape; SLOTS], align: bool, scale: f32, sample_rate: f32) -> [f32; SLOTS] {
    let mut signs: [f32; SLOTS] = core::array::from_fn(|slot| if shapes[slot].invert {-1.0} else {1.0});
    if !align {return signs;}
    let weight = |slot: usize| shapes[slot].gains[0] + shapes[slot].gains[1];
    let mut order: [usize; SLOTS] = core::array::from_fn(|slot| slot);
    order.sort_unstable_by(|first, second| weight(*second).total_cmp(&weight(*first)));
    let mut sum = [0.0f32; ALIGN_FRAMES];
    let mut wave = [0.0f32; ALIGN_FRAMES];
    let mut first = true;
    for slot in order.into_iter().filter(|slot| shapes[*slot].sounding) {
        attack(&shapes[slot], scale, sample_rate, &mut wave);
        if !first && sum.iter().zip(wave.iter()).map(|(total, value)| total * value).sum::<f32>() * signs[slot] < 0.0 {
            signs[slot] = -signs[slot];
        }
        first = false;
        sum.iter_mut().zip(wave.iter()).for_each(|(total, value)| *total += value * signs[slot]);
    }
    signs
}

// a layer's pre-attack in frames, from Sync at `bpm` or Length in ms, 0 without one or when the layer is silent
fn pre_frames(shape: &Shape, bpm: f32, sample_rate: f32) -> u32 {
    if !shape.sounding || shape.pre == Pre::Off {return 0;}
    let beats = SYNC_BEATS[(shape.sync.max(0.0) as usize).min(SYNC_BEATS.len() - 1)];
    let seconds = if beats > 0.0 {beats * 60.0 / bpm.max(20.0)} else {shape.length / 1000.0};
    (seconds.clamp(0.0, PRE_MAX) * sample_rate) as u32
}

impl Voice {
    fn start(&mut self, id: u32, age: u32, strength: f32, transpose: f32) {
        let restart = !self.active;
        self.active = true;
        self.scheduled = false;
        self.id = id;
        self.age = age;
        self.strength = strength;
        self.transpose = transpose;
        self.elapsed = 0;
        self.lead = 0;
        self.cut.reset();
        for (slot, sound) in self.sounds.iter_mut().enumerate() {
            *sound = Sound {noise: sound.noise, wires: sound.wires, band: sound.band, click: sound.click, colour: sound.colour,
                random: sound.random, sweep: sound.sweep, tone: sound.tone, ..Sound::default()};
            sound.random.reset(age.wrapping_mul(0x9E37_79B9) ^ (0x5C4A + slot as u32 * 0x2F1));
            let seed = age.wrapping_mul(0x85EB_CA6B) ^ (0x5C4B + slot as u32 * 0x1F3);
            sound.noise[0].reset(seed);
            sound.noise[1].reset(seed ^ 0xA5A5);
            sound.noise[2].reset(seed ^ 0x5A5A);
            sound.noise[3].reset(seed ^ 0xC3C3);
            sound.click.reset(seed ^ 0x3C3C, restart);
            if restart {
                sound.sweep.iter_mut().chain(sound.tone.iter_mut()).for_each(Svf::reset);
                sound.wires.iter_mut().flatten().for_each(Svf::reset);
                sound.band.iter_mut().for_each(Svf::reset);
                sound.colour = [[0.0; 3]; 2];
            }
            (sound.hit_at, sound.reverse_from, sound.graces) = (u32::MAX, u32::MAX, [u32::MAX; 2]);
        }
    }

    // places the pre-attack and the hits at the first render, when the tempo is known
    fn schedule(&mut self, shapes: &[Shape; SLOTS], align: bool, bpm: f32, sample_rate: f32) {
        self.scheduled = true;
        let signs = polarities(shapes, align, libm::exp2f(self.transpose / 12.0), sample_rate);
        self.sounds.iter_mut().zip(signs).for_each(|(sound, sign)| sound.sign = sign);
        let lengths: [u32; SLOTS] = core::array::from_fn(|slot| pre_frames(&shapes[slot], bpm, sample_rate));
        self.lead = lengths.iter().copied().max().unwrap_or(0);
        for ((sound, shape), length) in self.sounds.iter_mut().zip(shapes.iter()).zip(lengths) {
            sound.hit_at = self.lead + shape.delay;
            sound.pre = if length == 0 {None} else {Some(shape.pre)};
            sound.pre_length = length;
            let start = self.lead - length + shape.delay;
            match sound.pre {
                Some(Pre::Reverse) => sound.reverse_from = start,
                Some(Pre::Flam) => sound.graces[0] = start,
                Some(Pre::Ruff) => sound.graces = [start, start + length / 2],
                _ => {}
            }
        }
    }

    #[inline]
    fn render(&mut self, shapes: &[Shape; SLOTS], block: &Block, sample_rate: f32) -> [f32; 2] {
        let now = self.elapsed;
        self.elapsed = self.elapsed.saturating_add(1);
        let scale = libm::exp2f(self.transpose / 12.0);
        let mut out = [0.0f32; 2];
        let mut waiting = false;
        for (sound, shape) in self.sounds.iter_mut().zip(shapes.iter()) {
            let mut pre = [0.0f32; 2];
            if now == sound.reverse_from && sound.hit_at > now {
                sound.reverse(shape, self.strength * shape.amount, sound.hit_at - now, sample_rate, shape.curve);
                sound.retune(shape, scale, sample_rate);
            }
            if sound.graces.contains(&now) {
                let grace = match sound.pre {
                    Some(Pre::Ruff) => if now == sound.graces[0] {RUFF[0]} else {RUFF[1]},
                    _ => FLAM
                };
                sound.strike(shape, self.strength * shape.amount * grace, 1.0);
                sound.retune(shape, scale, sample_rate);
            }
            if now == sound.hit_at {
                if sound.pre == Some(Pre::Reverse) {
                    sound.oscillators.iter_mut().for_each(|oscillator| *oscillator = Oscillator::default());
                    (sound.wire, sound.body_noise) = (0.0, 0.0);
                }
                sound.strike(shape, self.strength, 1.0);
                sound.retune(shape, scale, sample_rate);
            }
            if now < sound.hit_at {waiting = true;}
            if sound.bend > 0.0001 && now % RETUNE == 0 {
                sound.bend *= shape.bend_fall;
                sound.retune(shape, scale, sample_rate);
            }
            let mut value = 0.0;
            let mut fundamental = 0.0;
            for (index, oscillator) in sound.oscillators.iter_mut().enumerate() {
                let sample = oscillator.next();
                if index == 0 {fundamental = sample / oscillator.amplitude().max(1e-12);}
                value += sample;
            }
            let fall = |level: f32, radius: f32, reversing: bool| if reversing {(level / radius).min(1.0)} else {level * radius};
            let (first, second) = (sound.noise[0].next(), sound.noise[1].next());
            let mut sides = [value, value];
            if sound.wait > 0 {
                sound.wait -= 1;
            } else if sound.wire > SILENT * 0.1 && shape.wire_level > 0.0 {
                let rattle = shape.tension + (1.0 - shape.tension) * 1.5 * fundamental.abs().min(1.0);
                let level = sound.wire * shape.wire_level * if sound.oscillators[0].amplitude() > 1e-9 {rattle} else {1.0};
                let whites = [first, first * block.spread[0] + second * block.spread[1]];
                for (side, white) in whites.into_iter().enumerate() {
                    let [high, low] = &mut sound.wires[side];
                    let band = low.process(high.process(white, &shape.wire[0]).high, &shape.wire[1]).low;
                    sides[side] += band * level;
                }
                sound.wire = fall(sound.wire, shape.wire_fall, sound.reversing);
            } else {
                sound.wire = 0.0;
            }
            if shape.noise_level > 0.0 && sound.body_noise > SILENT * 0.1 {
                let sources = sound.colour_noise(shape.noise_type, &block.spread);
                for (side, source) in sources.into_iter().enumerate() {
                    let band = sound.band[side].process(source, &sound.band_shape).band;
                    sides[side] += band * sound.body_noise * shape.noise_level;
                }
                sound.body_noise = fall(sound.body_noise, shape.noise_fall, sound.reversing);
            } else {
                sound.body_noise = 0.0;
            }
            if sound.clicked > 0 {
                let seconds = sound.clicked as f32 / sample_rate;
                if seconds < CLICK_LENGTH {
                    let click = sound.click.render(sound.clicked, seconds, &shape.click, 0.5) * shape.snap;
                    sides[0] += click;
                    sides[1] += click;
                    sound.clicked += 1;
                } else {
                    sound.clicked = 0;
                }
            }
            let target = if sound.reversing {&mut pre} else {&mut out};
            target[0] += sides[0] * shape.gains[0] * sound.sign;
            target[1] += sides[1] * shape.gains[1] * sound.sign;
            let length = sound.pre_length;
            let running = now < sound.hit_at && now + length >= sound.hit_at;
            match sound.pre {
                Some(Pre::Riser) if running => {
                    let progress = (now + length - sound.hit_at) as f32 / length as f32;
                    if now % RETUNE == 0 {
                        let hertz = (RISER_FROM * libm::powf(shape.pre_top / RISER_FROM, progress)).min(sample_rate * 0.45);
                        sound.sweep_shape = SvfCoefficients::new(hertz, RISER_Q, sample_rate);
                    }
                    let level = libm::powf(progress, shape.rise) * shape.amount * self.strength * RISER_GAIN;
                    let first = sound.random.next();
                    let whites = [first, first * block.spread[0] + sound.random.next() * block.spread[1]];
                    for (side, white) in whites.into_iter().enumerate() {
                        pre[side] += sound.sweep[side].process(white, &sound.sweep_shape).band * level * shape.gains[side];
                    }
                }
                Some(Pre::Suck) if running => {
                    let left = (sound.hit_at - now) as f32 / length as f32;
                    let level = libm::expf(-6.91 * left / shape.suck) * shape.amount * self.strength * SUCK_GAIN;
                    let first = sound.random.next();
                    let whites = [first, first * block.spread[0] + sound.random.next() * block.spread[1]];
                    whites.into_iter().enumerate().for_each(|(side, white)| pre[side] += white * level * shape.gains[side]);
                }
                _ => {}
            }
            if sound.pre.is_some() {
                for (side, value) in pre.iter().enumerate() {
                    out[side] += sound.tone[side].process(*value, &shape.pre_tone).low;
                }
            }
        }
        let cut = self.cut.next();
        let quiet = !waiting && self.elapsed > self.lead && self.sounds.iter().all(Sound::quiet);
        if quiet || self.cut.is_done() {self.active = false;}
        [out[0] * cut, out[1] * cut]
    }
}

// the per block values every voice shares
struct Block {
    spread: [f32; 2]
}

// a stereo room of four damped combs into two allpasses per side
struct Room {
    combs: [[[f32; ROOM_LINE]; 4]; 2],
    lengths: [[usize; 4]; 2],
    lows: [[f32; 4]; 2],
    passes: [[[f32; ROOM_LINE / 4]; 2]; 2],
    pass_lengths: [[usize; 2]; 2],
    index: usize
}

impl Room {
    fn new(sample_rate: f32) -> Self {
        let samples = |ms: f32, most: usize| ((ms * sample_rate / 1000.0) as usize).clamp(1, most - 1);
        Self {
            combs: [[[0.0; ROOM_LINE]; 4]; 2],
            lengths: core::array::from_fn(|side| ROOM_COMBS.map(|ms| samples(ms + side as f32 * ROOM_SPREAD, ROOM_LINE))),
            lows: [[0.0; 4]; 2],
            passes: [[[0.0; ROOM_LINE / 4]; 2]; 2],
            pass_lengths: core::array::from_fn(|side| ROOM_ALLPASSES.map(|ms| samples(ms + side as f32 * ROOM_SPREAD * 0.3, ROOM_LINE / 4))),
            index: 0
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> [f32; 2] {
        let index = self.index;
        self.index = self.index.wrapping_add(1);
        let mut out = [0.0f32; 2];
        for side in 0..2 {
            let mut sum = 0.0;
            for comb in 0..4 {
                let length = self.lengths[side][comb];
                let line = &mut self.combs[side][comb];
                let delayed = line[index % length];
                self.lows[side][comb] = delayed + (self.lows[side][comb] - delayed) * ROOM_DAMP;
                line[index % length] = input + self.lows[side][comb] * ROOM_FEEDBACK;
                sum += delayed;
            }
            for pass in 0..2 {
                let length = self.pass_lengths[side][pass];
                let line = &mut self.passes[side][pass];
                let delayed = line[index % length];
                line[index % length] = sum + delayed * 0.5;
                sum = delayed - sum * 0.5;
            }
            out[side] = sum * 0.25;
        }
        out
    }
}

pub struct LayeredSnare {
    sample_rate: f32,
    voices: [Voice; VOICES],
    hits: u32,
    fast: f32,
    slow: f32,
    drives: [Drive; 2],
    clippers: [Clipper; 2],
    room: Room,
    sides: [[f32; RENDER_QUANTUM]; 2],
    shaped: [f32; RENDER_QUANTUM]
}

impl LayeredSnare {
    pub fn new(sample_rate: f32) -> Self {
        Self {sample_rate, voices: [Voice::default(); VOICES], hits: 0, fast: 0.0, slow: 0.0,
            drives: [Drive::new(DRIVE_DC_BLOCK), Drive::new(DRIVE_DC_BLOCK)], clippers: [Clipper::new(), Clipper::new()],
            room: Room::new(sample_rate), sides: [[0.0; RENDER_QUANTUM]; 2], shaped: [0.0; RENDER_QUANTUM]}
    }

    fn shapes(&self, params: &LayeredSnareParams) -> [Shape; SLOTS] {
        let total = params.layers.iter().map(|layer| layer.level.clamp(0.0, 1.0)).sum::<f32>();
        let mix = 1.0 / libm::sqrtf(total.max(1.0));
        let soloed = params.layers.iter().any(|layer| layer.solo);
        core::array::from_fn(|slot| {
            let layer = &params.layers[slot];
            let audible = !layer.mute && (!soloed || layer.solo);
            let weight = if audible {layer.level.clamp(0.0, 1.0) * mix} else {0.0};
            Shape::of(layer, weight, self.sample_rate)
        })
    }

    /// `velocity` 0 to 1, `transpose` in semitones (key minus 60 on a track, 0 on a Playfield pad).
    pub fn note_on(&mut self, id: u32, velocity: f32, transpose: f32, params: &LayeredSnareParams) {
        self.hits = self.hits.wrapping_add(1);
        let strength = 1.0 - params.velocity * (1.0 - velocity.clamp(0.0, 1.0));
        let index = match params.play {
            Play::Poly => self.voices.iter().position(|voice| !voice.active).unwrap_or_else(|| {
                (0..VOICES).min_by_key(|index| self.voices[*index].age).unwrap_or(0)
            }),
            _ => 0
        };
        let hits = self.hits;
        self.voices[index].start(id, hits, strength, transpose);
    }

    /// Renders mono, the sum of both sides at half level.
    pub fn process(&mut self, params: &LayeredSnareParams, bpm: f32, output: &mut [f32]) {
        let mut right = [0.0f32; RENDER_QUANTUM];
        for chunk in output.chunks_mut(RENDER_QUANTUM) {
            let frames = chunk.len();
            self.process_stereo(params, bpm, chunk, &mut right[..frames]);
            chunk.iter_mut().zip(right.iter()).for_each(|(left, right)| *left = (*left + right) * 0.5);
        }
    }

    /// Renders both sides, at most one render quantum at a time.
    pub fn process_stereo(&mut self, params: &LayeredSnareParams, bpm: f32, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len().min(right.len());
        if frames > RENDER_QUANTUM {
            let (first_left, rest_left) = left.split_at_mut(RENDER_QUANTUM);
            let (first_right, rest_right) = right.split_at_mut(RENDER_QUANTUM);
            self.process_stereo(params, bpm, first_left, first_right);
            self.process_stereo(params, bpm, rest_left, rest_right);
            return;
        }
        let sample_rate = self.sample_rate;
        let shapes = self.shapes(params);
        let width = params.width.clamp(0.0, 1.0);
        let block = Block {
            spread: [libm::cosf(width * core::f32::consts::FRAC_PI_2), libm::sinf(width * core::f32::consts::FRAC_PI_2)]
        };
        for voice in self.voices.iter_mut().filter(|voice| voice.active && !voice.scheduled) {
            voice.schedule(&shapes, params.align, bpm, sample_rate);
        }
        for voice in self.voices.iter_mut().filter(|voice| voice.active) {
            let scale = libm::exp2f(voice.transpose / 12.0);
            voice.sounds.iter_mut().zip(shapes.iter()).for_each(|(sound, shape)| sound.retune(shape, scale, sample_rate));
        }
        for index in 0..frames {
            let [first, second] = self.voices.iter_mut().filter(|voice| voice.active)
                .map(|voice| voice.render(&shapes, &block, sample_rate))
                .fold([0.0, 0.0], |[left, right], [first, second]| [left + first, right + second]);
            self.sides[0][index] = first * OUTPUT_GAIN;
            self.sides[1][index] = second * OUTPUT_GAIN;
        }
        let punch = params.punch.clamp(-1.0, 1.0);
        if punch != 0.0 {
            let follow = |times: [f32; 2]| times.map(|time| 1.0 - libm::expf(-1.0 / (time * sample_rate)));
            let (fast, slow) = (follow(PUNCH_FAST), follow(PUNCH_SLOW));
            for index in 0..frames {
                let level = self.sides[0][index].abs().max(self.sides[1][index].abs());
                self.fast += (level - self.fast) * if level > self.fast {fast[0]} else {fast[1]};
                self.slow += (level - self.slow) * if level > self.slow {slow[0]} else {slow[1]};
                let ratio = self.fast.max(1e-6) / self.slow.max(1e-6);
                let gain = libm::powf(ratio, punch * PUNCH_POWER).clamp(PUNCH_FLOOR, 1.0);
                self.sides[0][index] *= gain;
                self.sides[1][index] *= gain;
            }
        }
        let volume = libm::powf(10.0, params.volume / 20.0);
        let clip = params.clip.clamp(0.0, 1.0);
        let room = params.room.clamp(0.0, 1.0) * ROOM_GAIN;
        let drive = params.drive.max(0.0);
        if room > 0.0 {
            for index in 0..frames {
                let wet = self.room.process((self.sides[0][index] + self.sides[1][index]) * 0.5);
                let (mid, side) = ((wet[0] + wet[1]) * 0.5, (wet[0] - wet[1]) * 0.5 * width);
                self.sides[0][index] += (mid + side) * room;
                self.sides[1][index] += (mid - side) * room;
            }
        }
        let outputs = [&mut left[..frames], &mut right[..frames]];
        for (side, output) in outputs.into_iter().enumerate() {
            self.drives[side].process(drive, DRIVE_BIAS_SNARE, sample_rate, &self.sides[side], &mut self.shaped[..frames]);
            if clip > 0.0 {
                self.shaped[..frames].iter_mut().for_each(|value| *value /= CLIP_CEILING);
                self.clippers[side].process(clip * CLIP_DRIVE, 1.0, &self.shaped, output);
                output.iter_mut().for_each(|value| *value *= CLIP_CEILING);
            } else {
                output.copy_from_slice(&self.shaped[..frames]);
            }
        }
        left[..frames].iter_mut().chain(right[..frames].iter_mut()).for_each(|value| *value *= volume);
    }

    pub fn is_silent(&self) -> bool {self.voices.iter().all(|voice| !voice.active)}

    /// Clears the room once nothing sounds.
    pub fn rest(&mut self) {self.room = Room::new(self.sample_rate);}

    voice_queries!(LayeredSnareParams, RELEASE);
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn render(params: &LayeredSnareParams, seconds: f32, bpm: f32) -> (Vec<f32>, LayeredSnare) {
        let mut engine = LayeredSnare::new(RATE);
        engine.note_on(1, 1.0, 0.0, params);
        let mut output = vec![0.0; (seconds * RATE) as usize];
        engine.process(params, bpm, &mut output);
        (output, engine)
    }

    fn peak(samples: &[f32]) -> f32 {samples.iter().fold(0.0, |peak, value| peak.max(value.abs()))}

    fn onset(samples: &[f32]) -> usize {
        let top = peak(samples);
        samples.iter().position(|value| value.abs() > top * 0.25).unwrap_or(usize::MAX)
    }

    // every layer with this pre-attack, `length` in ms
    fn every(params: LayeredSnareParams, pre: Pre, sync: f32, length: f32, amount: f32) -> LayeredSnareParams {
        LayeredSnareParams {layers: params.layers.map(|layer| Layer {pre, sync, length, amount, ..layer}), ..params}
    }

    // one layer of `kind`, plain, no shaping after
    fn alone(kind: Kind) -> LayeredSnareParams {
        LayeredSnareParams {punch: 0.0, clip: 0.0, room: 0.0,
            layers: [Layer::of(kind, 1.0), Layer::of(Kind::Nine, 0.0), Layer::of(Kind::Noise, 0.0)],
            ..LayeredSnareParams::default()}
    }

    #[test]
    fn every_type_and_extreme_stays_finite_and_bounded() {
        for index in 0..KINDS {
            let kind = Kind::of(index as f32);
            let low = Layer {tune: 0.25, decay: 0.02, tone: 0.0, bend: 0.0, strike: 0.0, position: 0.0, ring: 0.0,
                damp: 1.0, wires: 0.0, wire_decay: 0.02, wire_tone: 0.0, tension: 0.0, snap: 0.0, rim: 0.0, delay: 0.0,
                ..Layer::of(kind, 1.0)};
            let high = Layer {tune: 4.0, decay: 3.0, tone: 1.0, bend: 24.0, strike: 1.0, position: 1.0, ring: 1.0,
                damp: 0.0, wires: 1.0, wire_decay: 2.0, wire_tone: 1.0, tension: 1.0, snap: 1.0, rim: 1.0, delay: 0.05,
                ..Layer::of(kind, 1.0)};
            for (layer, pre) in [(low, Pre::Off), (high, Pre::Reverse), (high, Pre::Riser), (low, Pre::Ruff)] {
                let params = every(LayeredSnareParams {layers: [layer; SLOTS], punch: 1.0, drive: 24.0,
                    clip: 0.0, room: 1.0, ..LayeredSnareParams::default()}, pre, 0.0, 300.0, 1.0);
                let (samples, _) = render(&params, 1.0, 120.0);
                assert!(samples.iter().all(|value| value.is_finite()), "{kind:?}");
                assert!(peak(&samples) < 4.0, "{kind:?} {}", peak(&samples));
            }
        }
    }

    #[test]
    fn identical_renders() {
        let params = every(LayeredSnareParams::default(), Pre::Riser, 0.0, 250.0, 0.7);
        assert_eq!(render(&params, 0.8, 120.0).0, render(&params, 0.8, 120.0).0);
    }

    #[test]
    fn falls_silent_after_the_hit() {
        let (_, engine) = render(&alone(Kind::Maple), 3.0, 120.0);
        assert!(engine.is_silent());
    }

    #[test]
    fn every_type_sounds_at_a_like_level() {
        for index in 0..KINDS {
            let kind = Kind::of(index as f32);
            let (samples, _) = render(&alone(kind), 0.5, 120.0);
            let level = 20.0 * libm::log10f(peak(&samples));
            assert!((-9.0..0.0).contains(&level), "{kind:?} peaks at {level} dB");
        }
    }

    #[test]
    fn the_body_rings_at_its_type_and_tune() {
        for kind in [Kind::Maple, Kind::Deep, Kind::Piccolo, Kind::Nine] {
            for tune in [0.5, 1.0, 2.0] {
                let layer = Layer {tune, wires: 0.0, snap: 0.0, bend: 0.0, ring: 0.0, ..Layer::of(kind, 1.0)};
                let params = LayeredSnareParams {layers: [layer, Layer::of(kind, 0.0), Layer::of(kind, 0.0)], ..alone(kind)};
                let (samples, _) = render(&params, 0.2, 120.0);
                let crossings = samples.windows(2).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count() as f32;
                let expected = kind.hertz() * tune * 0.2;
                assert!((crossings - expected).abs() <= expected * 0.1 + 2.0, "{kind:?} {tune}: {crossings} vs {expected}");
            }
        }
    }

    #[test]
    fn a_pre_attack_moves_the_hit_by_its_length() {
        let plain = LayeredSnareParams::default();
        let reverse = every(plain, Pre::Reverse, 0.0, 250.0, 0.0);
        let (first, _) = render(&plain, 1.0, 120.0);
        let (second, _) = render(&reverse, 1.0, 120.0);
        assert!(onset(&first) < 100);
        assert_eq!(onset(&second), onset(&first) + (0.25 * RATE) as usize);
    }

    #[test]
    fn every_layer_hits_after_the_longest_pre_attack() {
        let plain = onset(&render(&LayeredSnareParams::default(), 0.2, 120.0).0);
        let mut params = LayeredSnareParams::default();
        params.layers[0] = Layer {pre: Pre::Suck, length: 100.0, amount: 0.0, ..params.layers[0]};
        params.layers[2] = Layer {pre: Pre::Flam, length: 300.0, amount: 0.0, ..params.layers[2]};
        assert_eq!(onset(&render(&params, 0.6, 120.0).0), plain + (0.3 * RATE) as usize);
        params.layers[2].mute = true;
        assert_eq!(onset(&render(&params, 0.6, 120.0).0), plain + (0.1 * RATE) as usize, "a muted layer waits for nothing");
    }

    #[test]
    fn a_shorter_pre_attack_starts_later_and_ends_on_the_hit() {
        let mut params = LayeredSnareParams {room: 0.0, punch: 0.0, clip: 0.0, ..LayeredSnareParams::default()};
        params.layers[1] = Layer {pre: Pre::Suck, length: 300.0, amount: 0.0, ..params.layers[1]};
        params.layers[0] = Layer {pre: Pre::Flam, length: 50.0, amount: 1.0, ..params.layers[0]};
        let (samples, _) = render(&params, 0.5, 120.0);
        assert!(peak(&samples[..(0.24 * RATE) as usize]) < 1e-6, "silent until the flam");
        assert!(peak(&samples[(0.25 * RATE) as usize..(0.26 * RATE) as usize]) > 0.05, "the grace note 50 ms before the hit");
    }

    #[test]
    fn invert_flips_a_layer() {
        let mut params = alone(Kind::Maple);
        let plain = render(&params, 0.2, 120.0).0;
        params.layers[0].invert = true;
        let flipped = render(&params, 0.2, 120.0).0;
        assert!(plain.iter().zip(flipped.iter()).all(|(first, second)| (first + second).abs() < 1e-6));
    }

    #[test]
    fn align_turns_a_cancelling_layer_around() {
        let layer = Layer {wires: 0.0, snap: 0.0, noise: 0.0, ..Layer::of(Kind::Maple, 1.0)};
        let mut params = LayeredSnareParams {layers: [layer, Layer {invert: true, level: 0.8, ..layer}, Layer::of(Kind::Noise, 0.0)],
            ..alone(Kind::Maple)};
        let cancelled = peak(&render(&params, 0.2, 120.0).0);
        params.align = true;
        let aligned = peak(&render(&params, 0.2, 120.0).0);
        assert!(aligned > cancelled * 4.0, "{cancelled} then {aligned}");
        params.layers[1].invert = false;
        assert_eq!(peak(&render(&params, 0.2, 120.0).0), aligned, "a layer already in phase stays");
    }

    #[test]
    fn sync_follows_the_tempo() {
        let params = every(LayeredSnareParams::default(), Pre::Suck, 5.0, 250.0, 0.0);
        let (fast, _) = render(&params, 1.5, 120.0);
        let (slow, _) = render(&params, 1.5, 60.0);
        assert_eq!(onset(&fast), (0.5 * RATE) as usize + onset(&render(&LayeredSnareParams::default(), 0.2, 120.0).0));
        assert_eq!(onset(&slow), onset(&fast) + (0.5 * RATE) as usize);
    }

    #[test]
    fn sync_has_a_sixty_fourth() {
        let params = every(LayeredSnareParams::default(), Pre::Suck, 1.0, 250.0, 0.0);
        let plain = onset(&render(&LayeredSnareParams::default(), 0.2, 120.0).0);
        assert_eq!(onset(&render(&params, 0.3, 120.0).0), plain + (0.03125 * RATE) as usize);
    }

    #[test]
    fn the_reverse_grows_into_the_hit() {
        let params = every(LayeredSnareParams {room: 0.0, punch: 0.0, ..LayeredSnareParams::default()}, Pre::Reverse, 0.0, 300.0, 0.7);
        let (samples, _) = render(&params, 0.6, 120.0);
        let window = |ms: f32| peak(&samples[(ms * RATE / 1000.0) as usize..((ms + 20.0) * RATE / 1000.0) as usize]);
        assert!(window(150.0) < window(220.0) && window(220.0) < window(275.0), "it rises");
        assert!(window(275.0) > window(300.0) * 0.1, "it reaches the hit");
    }

    #[test]
    fn riser_and_suck_lead_into_the_hit() {
        for pre in [Pre::Riser, Pre::Suck] {
            let params = every(LayeredSnareParams::default(), pre, 0.0, 300.0, 0.7);
            let (samples, _) = render(&params, 0.6, 120.0);
            let window = |ms: f32| peak(&samples[(ms * RATE / 1000.0) as usize..((ms + 20.0) * RATE / 1000.0) as usize]);
            assert!(window(50.0) < window(270.0), "{pre:?} rises");
            assert!(window(270.0) > 0.01, "{pre:?} is heard");
        }
    }

    #[test]
    fn a_flam_strikes_before_the_hit() {
        let params = every(LayeredSnareParams {room: 0.0, ..LayeredSnareParams::default()}, Pre::Flam, 0.0, 50.0, 0.7);
        let (samples, _) = render(&params, 0.3, 120.0);
        assert!(peak(&samples[..100]) > 0.05, "the grace note at once");
        assert!(peak(&samples[2400..2600]) > peak(&samples[2000..2300]), "the hit after the length");
    }

    #[test]
    fn mute_and_solo_silence_layers() {
        let mut params = LayeredSnareParams::default();
        params.layers.iter_mut().for_each(|layer| layer.mute = true);
        assert_eq!(peak(&render(&params, 0.3, 120.0).0), 0.0);
        let mut params = LayeredSnareParams::default();
        params.layers[1].solo = true;
        let solo = render(&params, 0.3, 120.0).0;
        params.layers[1].solo = false;
        params.layers[0].mute = true;
        params.layers[2].mute = true;
        assert_eq!(solo, render(&params, 0.3, 120.0).0);
    }

    #[test]
    fn layer_delay_shifts_its_layer() {
        let layer = Layer {wires: 0.0, ..Layer::of(Kind::Maple, 1.0)};
        let late = Layer {delay: 0.02, ..layer};
        let early = render(&LayeredSnareParams {layers: [layer, Layer::of(Kind::Nine, 0.0), Layer::of(Kind::Nine, 0.0)], ..alone(Kind::Maple)}, 0.2, 120.0).0;
        let later = render(&LayeredSnareParams {layers: [late, Layer::of(Kind::Nine, 0.0), Layer::of(Kind::Nine, 0.0)], ..alone(Kind::Maple)}, 0.2, 120.0).0;
        assert_eq!(onset(&later), onset(&early) + 960);
    }

    #[test]
    fn punch_raises_the_attack_over_the_tail() {
        let ratio = |punch: f32| {
            let (samples, _) = render(&LayeredSnareParams {punch, clip: 0.0, room: 0.0, ..LayeredSnareParams::default()}, 0.4, 120.0);
            peak(&samples[..480]) / peak(&samples[9600..12000])
        };
        assert!(ratio(1.0) > ratio(0.0) * 1.5 && ratio(0.0) > ratio(-1.0) * 1.2);
    }

    #[test]
    fn clip_keeps_under_its_ceiling() {
        let params = LayeredSnareParams {clip: 1.0, volume: 0.0, room: 0.0, ..LayeredSnareParams::default()};
        let level = peak(&render(&params, 0.5, 120.0).0);
        assert!(level <= CLIP_CEILING * 1.15, "{level}");
    }
}

#[cfg(test)]
mod noise_tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn noise_alone(noise_type: Noise, pitch: f32, width: f32) -> Vec<f32> {
        let layer = Layer {wires: 0.0, snap: 0.0, noise: 1.0, noise_type, noise_pitch: pitch, noise_width: width,
            noise_decay: 0.3, ..Layer::of(Kind::Maple, 1.0)};
        let silent = Layer {noise: 0.0, ..layer};
        let params = Quiet::params(layer);
        let mut engine = LayeredSnare::new(RATE);
        engine.note_on(1, 1.0, 0.0, &params);
        let mut output = vec![0.0; (0.4 * RATE) as usize];
        engine.process(&params, 120.0, &mut output);
        let params = Quiet::params(silent);
        let mut engine = LayeredSnare::new(RATE);
        engine.note_on(1, 1.0, 0.0, &params);
        let mut body = vec![0.0; (0.4 * RATE) as usize];
        engine.process(&params, 120.0, &mut body);
        output.iter_mut().zip(body.iter()).for_each(|(value, dry)| *value -= dry);
        output
    }

    struct Quiet;

    impl Quiet {
        fn params(layer: Layer) -> LayeredSnareParams {
            LayeredSnareParams {punch: 0.0, clip: 0.0, room: 0.0,
                layers: [layer, Layer::of(Kind::Nine, 0.0), Layer::of(Kind::Noise, 0.0)], ..LayeredSnareParams::default()}
        }
    }

    fn rms(samples: &[f32]) -> f32 {libm::sqrtf(samples.iter().map(|value| value * value).sum::<f32>() / samples.len() as f32)}

    // the frequency with the most energy, by correlating with sines a quarter tone apart
    fn strongest(samples: &[f32]) -> f32 {
        let mut best = (0.0, 0.0);
        let mut hertz = 200.0f32;
        while hertz < 12000.0 {
            let omega = core::f32::consts::TAU * hertz / RATE;
            let (mut re, mut im) = (0.0, 0.0);
            for (index, value) in samples.iter().enumerate() {
                re += value * libm::cosf(omega * index as f32);
                im += value * libm::sinf(omega * index as f32);
            }
            let power = re * re + im * im;
            if power > best.1 {best = (hertz, power);}
            hertz *= libm::exp2f(1.0 / 24.0);
        }
        best.0
    }

    #[test]
    fn every_noise_type_sounds_at_a_like_level() {
        for index in 0..6 {
            let kind = Noise::of(index as f32);
            let level = 20.0 * libm::log10f(rms(&noise_alone(kind, 3000.0, 0.6)[..4800]));
            assert!((-20.0..-13.0).contains(&level), "{kind:?} at {level} dB");
        }
    }

    #[test]
    fn a_narrow_noise_sounds_at_its_pitch() {
        for pitch in [800.0, 2000.0, 5000.0] {
            let samples = noise_alone(Noise::White, pitch, 0.0);
            let found = strongest(&samples[..4800]);
            assert!((found / pitch - 1.0).abs() < 0.08, "{pitch} found {found}");
        }
    }

    #[test]
    fn the_noise_falls_over_its_decay() {
        let samples = noise_alone(Noise::Pink, 3000.0, 0.6);
        assert!(rms(&samples[14000..14400]) < rms(&samples[..400]) * 0.05);
    }
}

