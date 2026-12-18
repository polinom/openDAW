use libm::{atan2f, cosf, expf, floorf, powf, sinf, sqrtf};

use crate::device::Settings;
use crate::line::{Line, LINE};

const PI: f32 = core::f32::consts::PI;
const CONTROL: u32 = 16;
const STAGES: usize = 3;
const OUTPUT_GAIN: f32 = 0.55;
const REFERENCE_SPEED: f32 = 0.14;
// the bow junction runs the string sharp, measured in cents and cents per Hz
const JUNCTION_CENTS: f32 = 2.8;
const JUNCTION_SLOPE: f32 = 0.0055;
const BOW_CHANGE_TIME: f32 = 0.012;
// the hair leaves the string before the bow stops, so a lifted string rings on
const LIFT_SHARE: f32 = 0.3;
const LIFTED: f32 = 0.25;
const ACCENT_TIME: f32 = 0.07;
const SCOOP_TIME: f32 = 0.09;
const SCOOP_RANGE: f32 = 3.0;
const VIBRATO_CENTS: f32 = 80.0;
const VIBRATO_FADE: f32 = 0.35;
const DETUNE_CENTS: f32 = 9.0;
const DRIFT_CENTS: f32 = 4.0;
const OPEN_RING: f32 = 4.0;
const SPICCATO_HOLD: f32 = 0.045;
const SPICCATO_LIFT: f32 = 0.03;
const PLUCK_WIDTH: f32 = 0.0014;
const PLUCK_GAIN: f32 = 2.0;
const SILENCE: f32 = 1.0e-5;
const CONTACT_REFERENCE: f32 = 0.4;
// sul ponticello lifts the upper partials, sul tasto rounds them off
const TILT: f32 = 2.5;
const TONE_POLE: f32 = 0.18;
const BOW_NOISE: f32 = 0.15;
// the bow's noise is rosin crackle: a short grain at every slip, and slips that come a little early or late
const SLIP: f32 = 0.5;
const SLIP_JITTER: f32 = 0.12;
const GRAIN_TIME: f32 = 0.0004;
const CRACKLE: f32 = 6.0;
const ATTACK_NOISE: f32 = 4.0;
// rosin noise of the slipping hair, pitch synchronous like the slip itself
const BOW_HISS: f32 = 0.6;
// the rosin noise runs through the string's own bridge loss, so Brightness darkens it with the tone
const HISS_POLES: usize = 2;
const HAND_TIME: f32 = 0.12;
const HAND_HOLD: f32 = 0.22;
const HAND_SPEED: f32 = 0.06;
const HAND_PRESSURE: f32 = 0.08;
const VIBRATO_WANDER: f32 = 0.1;
const DEPTH_WANDER: f32 = 0.25;
const WANDERS: usize = 4;
const SILENT_BLOCKS: u32 = 64;

pub const ARCO: i32 = 0;
pub const TREMOLO: i32 = 1;
pub const SPICCATO: i32 = 2;
pub const PIZZICATO: i32 = 3;

// (T60 of the bowed loop at 440 Hz in seconds, brightness, stiffness, rosin grit, friction slope offset)
// WASM CONTRACT: the order mirrors the String labels in schema.json
const MATERIALS: [(f32, f32, f32, f32, f32); 5] = [
    (5.0, 1.0, 1.0, 0.8, 0.0),
    (2.6, 0.78, 0.45, 1.2, 0.08),
    (3.6, 0.88, 0.6, 1.0, 0.04),
    (1.8, 0.72, 0.35, 1.4, 0.12),
    (1.1, 0.58, 0.2, 2.4, 0.2)
];

#[inline]
fn lcg(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    (*state >> 8) as f32 / 8388608.0 - 1.0
}

#[inline]
fn allpass_delay(coefficient: f32, omega: f32) -> f32 {
    let (s, c) = (sinf(omega), cosf(omega));
    -(atan2f(-s, coefficient + c) - atan2f(-coefficient * s, 1.0 + coefficient * c)) / omega
}

#[inline]
fn one_pole_delay(coefficient: f32, omega: f32) -> f32 {
    let keep = 1.0 - coefficient;
    atan2f(keep * sinf(omega), 1.0 - keep * cosf(omega)) / omega
}

fn follow(time: f32, sample_rate: f32) -> f32 {
    1.0 - expf(-1.0 / (time.max(1.0e-4) * sample_rate))
}

pub fn hertz(pitch: f32, base: f32) -> f32 {
    base * powf(2.0, (pitch - 69.0) / 12.0)
}

// the allpass coefficient that makes partial n run sharp like a string with inharmonicity `stiffness` (B)
fn dispersion(stiffness: f32, frequency: f32, sample_rate: f32) -> f32 {
    let period = sample_rate / frequency;
    let partial = floorf((5000.0 / frequency).min(0.4 * sample_rate / frequency)).min(30.0);
    if stiffness <= 0.0 || partial < 2.0 {
        return 0.0;
    }
    let stretch = sqrtf(1.0 + stiffness * partial * partial);
    let wanted = period * (1.0 - 1.0 / stretch);
    let (low, high) = (2.0 * PI * frequency / sample_rate, 2.0 * PI * frequency * partial * stretch / sample_rate);
    let stages = STAGES as f32;
    let budget = period * 0.5;
    let (mut lower, mut upper) = (-0.9f32, 0.0f32);
    for _ in 0..20 {
        let middle = 0.5 * (lower + upper);
        let spread = stages * (allpass_delay(middle, low) - allpass_delay(middle, high));
        if spread > wanted || stages * allpass_delay(middle, low) > budget {
            lower = middle;
        } else {
            upper = middle;
        }
    }
    upper
}

pub fn friction(difference: f32, slope: f32) -> f32 {
    let sample = (difference + 0.001) * slope;
    powf(sample.abs() + 0.75, -4.0).clamp(0.01, 1.0)
}

pub struct Voice {
    neck: Line,
    bridge: Line,
    pub active: bool,
    pub gate: bool,
    pub key: u32,
    pub started: u64,
    pub string: usize,
    pub level: f32,
    pub pitch: f32,
    open: f32,
    target: f32,
    scoop: f32,
    velocity: f32,
    pan: f32,
    sample_rate: f32,
    seed: u32,
    noise: u32,
    noise_state: f32,
    hair_state: f32,
    tone_state: f32,
    hiss_state: [f32; HISS_POLES],
    slipping: bool,
    rough: f32,
    grain: f32,
    wander: [(f32, f32); WANDERS],
    wander_clock: f32,
    age: f32,
    vibrato_phase: f32,
    drift_phase: f32,
    detune: f32,
    contact: f32,
    contact_target: f32,
    contact_follow: f32,
    speed: f32,
    speed_target: f32,
    speed_follow: f32,
    direction: f32,
    direction_target: f32,
    tremolo_phase: f32,
    accent: f32,
    lift_in: u32,
    pluck_left: u32,
    pluck_width: u32,
    pluck_amount: f32,
    bridge_state: f32,
    finger_state: f32,
    allpass: [(f32, f32); STAGES],
    dispersion: f32,
    dispersion_for: f32,
    dispersion_stiffness: f32,
    bridge_coefficient: f32,
    finger_coefficient: f32,
    fingered: bool,
    loss: f32,
    loss_target: f32,
    neck_delay: f32,
    bridge_delay: f32,
    neck_step: f32,
    bridge_step: f32,
    control: u32,
    quiet: u32,
    articulation: i32
}

impl Voice {
    pub fn init(&mut self, sample_rate: f32, seed: u32) {
        self.sample_rate = sample_rate;
        self.seed = seed | 1;
        self.noise = seed | 1;
        self.direction_target = 1.0;
        self.kill();
    }

    pub fn kill(&mut self) {
        self.neck.clear();
        self.bridge.clear();
        self.active = false;
        self.gate = false;
        self.key = u32::MAX;
        self.level = 0.0;
        self.contact = 0.0;
        self.contact_target = 0.0;
        self.speed = 0.0;
        self.speed_target = 0.0;
        self.bridge_state = 0.0;
        self.finger_state = 0.0;
        self.allpass = [(0.0, 0.0); STAGES];
        self.hair_state = 0.0;
        self.tone_state = 0.0;
        self.hiss_state = [0.0; HISS_POLES];
        self.slipping = false;
        self.rough = 0.0;
        self.grain = 0.0;
        self.wander = [(0.0, 0.0); WANDERS];
        self.wander_clock = 0.0;
        self.pluck_left = 0;
        self.lift_in = 0;
        self.quiet = 0;
        self.neck_step = 0.0;
        self.bridge_step = 0.0;
    }

    pub fn start(&mut self, key: u32, pitch: f32, velocity: f32, string: usize, open: f32, pan: f32, now: u64, settings: &Settings) {
        let ringing = self.active;
        self.key = key;
        self.started = now;
        self.string = string;
        self.open = open;
        self.velocity = velocity.clamp(0.0, 1.0);
        self.pan = pan.clamp(-1.0, 1.0);
        self.target = pitch;
        self.scoop = -SCOOP_RANGE * settings.scoop;
        if !ringing {
            self.pitch = pitch;
            self.loss = 1.0;
            self.drift_phase = (lcg(&mut self.seed) + 1.0) * PI;
            self.detune = lcg(&mut self.seed);
        }
        self.age = 0.0;
        self.vibrato_phase = 0.0;
        self.tremolo_phase = 0.0;
        self.gate = true;
        self.active = true;
        self.quiet = 0;
        self.articulation = settings.articulation;
        self.direction_target = -self.direction_target;
        if !ringing {
            self.direction = self.direction_target;
        }
        self.accent = self.velocity * settings.velocity;
        let attack = if self.articulation == SPICCATO {0.004} else {settings.attack};
        self.contact_follow = follow(attack * 0.5, self.sample_rate);
        self.speed_follow = follow(attack, self.sample_rate);
        let bowed = self.articulation != PIZZICATO;
        self.contact_target = if bowed {1.0} else {0.0};
        self.speed_target = if bowed {1.0} else {0.0};
        self.lift_in = if self.articulation == SPICCATO {((SPICCATO_HOLD * (0.6 + self.velocity)) * self.sample_rate) as u32} else {0};
        if self.articulation == PIZZICATO {
            self.pluck_width = ((PLUCK_WIDTH * (1.4 - 0.6 * self.velocity)) * self.sample_rate).max(2.0) as u32;
            self.pluck_left = self.pluck_width;
            self.pluck_amount = PLUCK_GAIN * (0.15 + 0.85 * self.velocity);
        }
        self.control = 0;
        self.update(settings, true);
    }

    pub fn glide_to(&mut self, key: u32, pitch: f32, velocity: f32, settings: &Settings) {
        self.key = key;
        self.target = pitch;
        self.velocity = velocity.clamp(0.0, 1.0);
        self.gate = true;
        if self.articulation == PIZZICATO || self.articulation == SPICCATO {
            let string = self.string;
            let open = self.open;
            self.start(key, pitch, velocity, string, open, self.pan, self.started + 1, settings);
        }
    }

    pub fn release(&mut self, settings: &Settings) {
        if !self.gate {
            return;
        }
        self.gate = false;
        self.contact_target = 0.0;
        self.speed_target = 0.0;
        self.contact_follow = follow(settings.release * LIFT_SHARE, self.sample_rate);
        self.speed_follow = follow(settings.release, self.sample_rate);
    }

    fn update(&mut self, settings: &Settings, jump: bool) {
        let sample_rate = self.sample_rate;
        let step = CONTROL as f32 / sample_rate;
        let glide_time = 0.6 * settings.slide * settings.slide;
        self.pitch = if jump || glide_time < 1.0e-3 {self.target} else {self.pitch + (self.target - self.pitch) * follow(glide_time, 1.0 / step)};
        self.scoop *= 1.0 - follow(SCOOP_TIME, 1.0 / step);
        self.age += step;
        self.wander_clock -= step;
        if self.wander_clock <= 0.0 {
            self.wander_clock = HAND_HOLD * (0.6 + 0.4 * (lcg(&mut self.seed) + 1.0));
            for wander in &mut self.wander {
                wander.0 = lcg(&mut self.seed);
            }
        }
        let hand_follow = follow(HAND_TIME, 1.0 / step);
        for wander in &mut self.wander {
            wander.1 += (wander.0 - wander.1) * hand_follow;
        }
        let fade = ((self.age - settings.delay) / VIBRATO_FADE).clamp(0.0, 1.0);
        self.vibrato_phase += 2.0 * PI * settings.rate * (1.0 + VIBRATO_WANDER * self.wander[2].1) * step;
        if self.vibrato_phase > 2.0 * PI {
            self.vibrato_phase -= 2.0 * PI;
        }
        self.drift_phase += 2.0 * PI * 0.23 * step;
        if self.drift_phase > 2.0 * PI {
            self.drift_phase -= 2.0 * PI;
        }
        let cents = VIBRATO_CENTS * settings.vibrato * fade * (1.0 + DEPTH_WANDER * self.wander[3].1) * sinf(self.vibrato_phase)
            + settings.detune * (DETUNE_CENTS * self.detune + DRIFT_CENTS * sinf(self.drift_phase));
        let pitch = self.pitch + self.scoop + cents / 100.0;
        let frequency = hertz(pitch, settings.base).clamp(20.0, 0.4 * sample_rate);
        let material = MATERIALS[settings.material.clamp(0, 4) as usize];
        let wound = 1.0 - 0.25 * ((64.0 - self.open) / 36.0).clamp(0.0, 1.0);
        let contact = 1.25 - 0.5 * settings.position.clamp(0.0, 1.0);
        self.bridge_coefficient = ((0.2 + 0.75 * settings.brightness) * material.1 * wound * contact * (1.0 - 0.5 * settings.mute)).clamp(0.05, 0.98);
        self.fingered = (self.pitch - self.open).abs() > 0.3;
        self.finger_coefficient = 1.0 - 0.7 * settings.finger;
        let base_frequency = hertz(self.target, settings.base).clamp(20.0, 0.4 * sample_rate);
        let stiffness = 6.0e-5 * settings.stiffness * settings.stiffness * material.2 * powf(base_frequency / 196.0, 0.5) * 4.0;
        if jump || (base_frequency - self.dispersion_for).abs() > 0.02 * base_frequency
            || (stiffness - self.dispersion_stiffness).abs() > 0.02 * self.dispersion_stiffness.max(1.0e-7) {
            self.dispersion = dispersion(stiffness, base_frequency, sample_rate);
            self.dispersion_for = base_frequency;
            self.dispersion_stiffness = stiffness;
        }
        let omega = 2.0 * PI * frequency / sample_rate;
        let finger_delay = if self.fingered {one_pole_delay(self.finger_coefficient, omega)} else {0.0};
        let junction = powf(2.0, (JUNCTION_CENTS + JUNCTION_SLOPE * frequency) / 1200.0);
        let total = sample_rate * junction / frequency - one_pole_delay(self.bridge_coefficient, omega) - finger_delay
            - STAGES as f32 * allpass_delay(self.dispersion, omega);
        let beta = 0.02 * powf(12.0, settings.position.clamp(0.0, 1.0));
        let total = total.clamp(5.0, (LINE - 16) as f32);
        let bridge = (total * beta).clamp(2.0, total - 2.0);
        let neck = total - bridge;
        if jump {
            self.neck_delay = neck;
            self.bridge_delay = bridge;
            self.neck_step = 0.0;
            self.bridge_step = 0.0;
        } else {
            self.neck_step = (neck - self.neck_delay) / CONTROL as f32;
            self.bridge_step = (bridge - self.bridge_delay) / CONTROL as f32;
        }
        let ring = if !self.gate && self.contact < LIFTED {
            let seconds = 0.05 * powf(60.0, settings.ring);
            if self.fingered {seconds} else {seconds * OPEN_RING}
        } else {
            material.0 * powf(440.0 / frequency, 0.4)
        };
        self.loss_target = powf(10.0, -3.0 / (frequency * ring));
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32], settings: &Settings) {
        if !self.active {
            return;
        }
        let sample_rate = self.sample_rate;
        let material = MATERIALS[settings.material.clamp(0, 4) as usize];
        let direction_follow = follow(BOW_CHANGE_TIME, sample_rate);
        let accent_decay = 1.0 - follow(ACCENT_TIME, sample_rate);
        let loss_follow = follow(0.01, sample_rate);
        let tremolo_step = PI * settings.tremolo / sample_rate;
        let velocity_scale = 1.0 - settings.velocity + settings.velocity * 1.25 * self.velocity;
        let top_speed = (0.03 + 0.22 * settings.speed) * velocity_scale;
        let grit = settings.rosin * material.3;
        let grain_decay = expf(-1.0 / (GRAIN_TIME * sample_rate));
        let output_gain = OUTPUT_GAIN * (1.0 + 0.8 * settings.finger);
        let reference_speed = REFERENCE_SPEED * velocity_scale.max(0.2);
        // the same arm weight grips harder near the bridge, as in Schelleng's diagram
        let tilt = (TILT * (CONTACT_REFERENCE - settings.position)).clamp(-0.6, 1.5);
        let grip = sqrtf(powf(12.0, settings.position.clamp(0.0, 1.0) - CONTACT_REFERENCE));
        let (gain_left, gain_right) = {
            let pan = self.pan * settings.width;
            (sqrtf(0.5 * (1.0 - pan)), sqrtf(0.5 * (1.0 + pan)))
        };
        let mut energy = 0.0f32;
        for index in 0..left.len() {
            if self.control == 0 {
                self.update(settings, false);
            }
            self.control = (self.control + 1) % CONTROL;
            self.neck_delay += self.neck_step;
            self.bridge_delay += self.bridge_step;
            if self.lift_in > 0 {
                self.lift_in -= 1;
                if self.lift_in == 0 {
                    self.contact_target = 0.0;
                    self.speed_target = 0.0;
                    self.contact_follow = follow(SPICCATO_LIFT, sample_rate);
                    self.speed_follow = follow(SPICCATO_LIFT, sample_rate);
                }
            }
            self.contact += (self.contact_target - self.contact) * self.contact_follow;
            self.speed += (self.speed_target - self.speed) * self.speed_follow;
            self.accent *= accent_decay;
            self.loss += (self.loss_target - self.loss) * loss_follow;
            if self.articulation == TREMOLO && self.gate {
                self.tremolo_phase += tremolo_step;
                if self.tremolo_phase > 2.0 * PI {
                    self.tremolo_phase -= 2.0 * PI;
                }
                self.direction_target = (2.5 * sinf(self.tremolo_phase + 0.5 * PI)).clamp(-1.0, 1.0);
            }
            self.direction += (self.direction_target - self.direction) * direction_follow;
            let nut_in = self.neck.read(self.neck_delay);
            let bridge_in = self.bridge.read(self.bridge_delay);
            self.bridge_state += self.bridge_coefficient * (bridge_in - self.bridge_state);
            let mut stiff = self.bridge_state;
            for state in &mut self.allpass {
                let output = self.dispersion * stiff + state.0 - self.dispersion * state.1;
                *state = (stiff, output);
                stiff = output;
            }
            let bridge_reflection = -stiff * self.loss;
            let nut_reflection = if self.fingered {
                self.finger_state += self.finger_coefficient * (nut_in - self.finger_state);
                -self.finger_state * (1.0 - 0.04 * settings.finger)
            } else {
                -nut_in
            };
            let string_velocity = bridge_reflection + nut_reflection;
            let mut injected = 0.0;
            let mut hiss = 0.0;
            if self.contact > 1.0e-4 {
                let white = lcg(&mut self.noise);
                self.noise_state += 0.3 * (white - self.noise_state);
                self.hair_state += 0.05 * (white - self.hair_state);
                let hand = self.wander[0].1 * HAND_SPEED * settings.detune.max(0.25);
                let bow = self.direction * self.speed * top_speed * (1.0 + hand + 0.3 * grit * self.noise_state);
                let pressure = (settings.pressure * (1.0 + 0.6 * self.accent + HAND_PRESSURE * self.wander[1].1)).clamp(0.0, 1.0);
                let slope = (4.2 - 3.6 * pressure + material.4).clamp(0.5, 6.0) * (1.0 - 0.45 * settings.finger) * reference_speed / top_speed.max(0.01) * grip * (1.0 + self.rough);
                let difference = bow - string_velocity;
                let stick = friction(difference, slope);
                injected = difference * stick * self.contact;
                let hair = (white - self.hair_state) * (1.0 + ATTACK_NOISE * self.accent) * self.contact * self.speed * top_speed;
                injected += hair * grit * BOW_NOISE;
                let slipping = stick < SLIP;
                if slipping && !self.slipping {
                    self.rough = lcg(&mut self.seed) * SLIP_JITTER * grit;
                    let size = 0.4 + 0.6 * (lcg(&mut self.seed) + 1.0) * 0.5;
                    self.grain = size * self.contact * self.speed * top_speed * (1.0 + ATTACK_NOISE * self.accent) * grit;
                }
                self.slipping = slipping;
                hiss = (white - self.hair_state) * (self.grain * CRACKLE + hair * grit * (1.0 - stick) * BOW_HISS) / grip;
                self.grain *= grain_decay;
            }
            if self.pluck_left > 0 {
                let along = (self.pluck_width - self.pluck_left) as f32 / self.pluck_width as f32;
                injected += self.pluck_amount * sinf(PI * along);
                self.pluck_left -= 1;
            }
            self.neck.push(bridge_reflection + injected);
            self.bridge.push(nut_reflection + injected);
            for state in &mut self.hiss_state {
                *state += self.bridge_coefficient * (hiss - *state);
                hiss = *state;
            }
            let heard = bridge_in + hiss;
            self.tone_state += TONE_POLE * (heard - self.tone_state);
            let value = (heard + tilt * (heard - self.tone_state)) * output_gain;
            energy += value * value;
            left[index] += value * gain_left;
            right[index] += value * gain_right;
        }
        self.level = sqrtf(energy / left.len().max(1) as f32);
        if !self.gate && self.contact < 1.0e-3 && self.pluck_left == 0 && self.level < SILENCE {
            self.quiet += 1;
            if self.quiet > SILENT_BLOCKS {
                self.kill();
            }
        } else {
            self.quiet = 0;
        }
    }
}

pub struct Sympathetic {
    line: Line,
    delay: f32,
    state: f32,
    loss: f32,
    coefficient: f32,
    pitch: f32,
    base: f32,
    sample_rate: f32
}

impl Sympathetic {
    pub fn init(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate;
        self.pitch = -1.0;
        self.line.clear();
        self.state = 0.0;
    }

    pub fn clear(&mut self) {
        self.line.clear();
        self.state = 0.0;
    }

    pub fn tune(&mut self, pitch: f32, base: f32) {
        if pitch == self.pitch && base == self.base {
            return;
        }
        self.pitch = pitch;
        self.base = base;
        let frequency = hertz(pitch, base).clamp(20.0, 0.4 * self.sample_rate);
        self.coefficient = 0.55;
        let omega = 2.0 * PI * frequency / self.sample_rate;
        self.delay = (self.sample_rate / frequency - one_pole_delay(self.coefficient, omega)).clamp(2.0, (LINE - 8) as f32);
        self.loss = powf(10.0, -3.0 / (frequency * 2.5));
    }

    #[inline]
    pub fn tick(&mut self, input: f32) -> f32 {
        let output = self.line.read(self.delay);
        self.state += self.coefficient * (output - self.state);
        self.line.push(input + self.state * self.loss);
        output
    }
}
