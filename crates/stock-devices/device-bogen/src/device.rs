use abi::{float_value, int_value, Block, EventRecord, Instrument, ParamValue, EVENT_CHOKE, EVENT_NOTE_ON};
use dsp::simple_limiter::SimpleLimiter;
use math::value_mapping::{Decibel, Exponential, Linear, LinearInteger};

use crate::body::{Body, BODY_COUNT};
use crate::string::{Sympathetic, Voice};

pub const VOICES: usize = 6;
pub const STRINGS: usize = 6;
const STACK: usize = 16;
const SCRATCH: usize = 128;
const CLIP_KNEE: f32 = 0.8;
const BODY_SPREAD: f32 = 0.012;
const SYMPATHETIC_SEND: f32 = 0.02;
const SYMPATHETIC_GAIN: f32 = 0.8;
const STRING_PAN: f32 = 0.6;
const BROADCAST_VALUES: u32 = 3 * VOICES as u32;

const MODE_MAPPING: LinearInteger = LinearInteger {min: 0, max: 2};
const STRINGS_MAPPING: LinearInteger = LinearInteger {min: 1, max: 6};
const NOTE_MAPPING: LinearInteger = LinearInteger {min: 12, max: 96};
const MATERIAL_MAPPING: LinearInteger = LinearInteger {min: 0, max: 4};
const BODY_MAPPING: LinearInteger = LinearInteger {min: 0, max: BODY_COUNT as i32 - 1};
const ARTICULATION_MAPPING: LinearInteger = LinearInteger {min: 0, max: 3};
const TUNING_MAPPING: LinearInteger = LinearInteger {min: 0, max: 6};
const ROOT_MAPPING: LinearInteger = LinearInteger {min: 0, max: 11};
const ATTACK_MAPPING: Exponential = Exponential {min: 0.003, max: 2.0};
const RELEASE_MAPPING: Exponential = Exponential {min: 0.01, max: 3.0};
const TREMOLO_MAPPING: Exponential = Exponential {min: 2.0, max: 24.0};
const RATE_MAPPING: Exponential = Exponential {min: 1.0, max: 12.0};
const DELAY_MAPPING: Linear = Linear {min: 0.0, max: 2.0};
const UNIPOLAR: Linear = Linear::unipolar();
const VOLUME_MAPPING: Decibel = Decibel::default_volume();

pub mod param {
    pub const MODE: usize = 0;
    pub const STRINGS: usize = 1;
    pub const STRING_1: usize = 2;
    pub const MATERIAL: usize = 8;
    pub const BODY: usize = 9;
    pub const SIZE: usize = 10;
    pub const RESONANCE: usize = 11;
    pub const PRESSURE: usize = 12;
    pub const SPEED: usize = 13;
    pub const POSITION: usize = 14;
    pub const ROSIN: usize = 15;
    pub const VELOCITY: usize = 16;
    pub const ATTACK: usize = 17;
    pub const RELEASE: usize = 18;
    pub const ARTICULATION: usize = 19;
    pub const TREMOLO: usize = 20;
    pub const BRIGHTNESS: usize = 21;
    pub const STIFFNESS: usize = 22;
    pub const FINGER: usize = 23;
    pub const RING: usize = 24;
    pub const SYMPATHETIC: usize = 25;
    pub const VIBRATO: usize = 26;
    pub const RATE: usize = 27;
    pub const DELAY: usize = 28;
    pub const SLIDE: usize = 29;
    pub const SCOOP: usize = 30;
    pub const MUTE: usize = 31;
    pub const DETUNE: usize = 32;
    pub const WIDTH: usize = 33;
    pub const VOLUME: usize = 34;
    pub const TUNING: usize = 35;
    pub const ROOT: usize = 36;
    pub const COUNT: usize = 37;
}

// WASM CONTRACT: BogenDeviceBox field keys, parameter n is field 10 + n
const FIRST_FIELD: u16 = 10;

// cents from equal temperament per step above the root: equal, just, pythagorean, shruti, maqam rast, maqam bayati, turkish (Arel-Ezgi-Uzdilek)
const TUNINGS: [[f32; 12]; 7] = [
    [0.0; 12],
    [0.0, 11.7, 3.9, 15.6, -13.7, -2.0, -9.8, 2.0, 13.7, -15.6, 17.6, -11.7],
    [0.0, -9.8, 3.9, -5.9, 7.8, -2.0, 11.7, 2.0, -7.8, 5.9, -3.9, 9.8],
    [0.0, -9.8, 3.9, -5.9, -13.7, -2.0, -9.8, 2.0, -7.8, -15.6, -3.9, -11.7],
    [0.0, 0.0, 0.0, 0.0, -50.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -50.0],
    [0.0, 0.0, -50.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    [0.0, -9.4, 3.8, -5.7, -15.1, -2.0, -11.3, 2.0, -7.5, 5.7, -3.8, -11.3]
];

pub const STRINGS_MODE: i32 = 0;
pub const MONO: i32 = 1;
pub const POLY: i32 = 2;

pub struct Settings {
    pub mode: i32,
    pub strings: i32,
    pub notes: [i32; STRINGS],
    pub material: i32,
    pub body: i32,
    pub size: f32,
    pub resonance: f32,
    pub pressure: f32,
    pub speed: f32,
    pub position: f32,
    pub rosin: f32,
    pub velocity: f32,
    pub attack: f32,
    pub release: f32,
    pub articulation: i32,
    pub tremolo: f32,
    pub brightness: f32,
    pub stiffness: f32,
    pub finger: f32,
    pub ring: f32,
    pub sympathetic: f32,
    pub vibrato: f32,
    pub rate: f32,
    pub delay: f32,
    pub slide: f32,
    pub scoop: f32,
    pub mute: f32,
    pub detune: f32,
    pub width: f32,
    pub gain: f32,
    pub tuning: i32,
    pub root: i32,
    pub base: f32
}

impl Settings {
    pub const DEFAULT: Settings = Settings {
        mode: STRINGS_MODE, strings: 4, notes: [55, 62, 69, 76, 81, 86], material: 0, body: 1, size: 0.5, resonance: 0.5,
        pressure: 0.55, speed: 0.5, position: 0.4, rosin: 0.3, velocity: 0.6, attack: 0.08, release: 0.15, articulation: 0,
        tremolo: 8.0, brightness: 0.55, stiffness: 0.3, finger: 0.1, ring: 0.3, sympathetic: 0.25, vibrato: 0.25, rate: 5.5,
        delay: 0.35, slide: 0.2, scoop: 0.0, mute: 0.0, detune: 0.1, width: 0.5, gain: 0.5011872, tuning: 0, root: 0, base: 440.0
    };
}

#[derive(Clone, Copy)]
struct Held {
    key: u32,
    pitch: f32,
    velocity: f32
}

pub struct State {
    voices: [Voice; VOICES],
    sympathetic: [Sympathetic; STRINGS],
    bodies: [Body; 2],
    body_dirty: bool,
    pub settings: Settings,
    held: [Held; STACK],
    held_count: usize,
    now: u64,
    dc: [(f32, f32); 2],
    limiter: SimpleLimiter,
    sample_rate: f32,
    ids: [u32; param::COUNT],
    broadcast: u32
}

impl State {
    pub fn init_in_place(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate;
        for (index, voice) in self.voices.iter_mut().enumerate() {
            voice.init(sample_rate, 0x9e37_79b9u32.wrapping_mul(index as u32 + 1));
        }
        for string in &mut self.sympathetic {
            string.init(sample_rate);
        }
        for body in &mut self.bodies {
            body.init(sample_rate);
        }
        self.settings = Settings::DEFAULT;
        self.body_dirty = true;
        self.limiter.prepare(sample_rate);
        self.clear_runtime();
    }

    fn clear_runtime(&mut self) {
        for voice in &mut self.voices {
            voice.kill();
        }
        for string in &mut self.sympathetic {
            string.clear();
        }
        for body in &mut self.bodies {
            body.clear();
        }
        self.held_count = 0;
        self.dc = [(0.0, 0.0); 2];
        self.limiter.clear();
    }

    pub fn voice(&self, index: usize) -> &Voice {&self.voices[index]}

    pub fn sounding(&self) -> usize {self.voices.iter().filter(|voice| voice.active).count()}

    pub fn tuned(&self, pitch: f32) -> f32 {
        let step = ((libm::roundf(pitch) as i32 - self.settings.root) % 12 + 12) % 12;
        pitch + TUNINGS[self.settings.tuning.clamp(0, 6) as usize][step as usize] / 100.0
    }

    fn string_count(&self) -> usize {self.settings.strings.clamp(1, STRINGS as i32) as usize}

    fn open(&self, string: usize) -> f32 {self.settings.notes[string] as f32}

    // the string a player takes for `pitch`: the highest one tuned at or below it, a free one when `free` asks
    pub fn string_for(&self, pitch: f32, free: bool) -> usize {
        let count = self.string_count();
        let reach = |string: &usize| self.open(*string) <= pitch + 0.01;
        let highest = |accept: &dyn Fn(usize) -> bool| (0..count).filter(reach).filter(|string| accept(*string))
            .max_by(|first, second| self.open(*first).total_cmp(&self.open(*second)));
        let lowest = || (0..count).min_by(|first, second| self.open(*first).total_cmp(&self.open(*second))).unwrap_or(0);
        if free {
            if let Some(string) = highest(&|string| !self.voices[string].gate) {
                return string;
            }
        }
        highest(&|_| true).unwrap_or_else(lowest)
    }

    fn pan_of(&self, string: usize) -> f32 {
        let count = self.string_count();
        if count < 2 {
            return 0.0;
        }
        let rank = (0..count).filter(|other| self.open(*other) < self.open(string)).count();
        (rank as f32 / (count - 1) as f32 * 2.0 - 1.0) * STRING_PAN
    }

    pub fn note_on(&mut self, key: u32, pitch: f32, velocity: f32) {
        self.now += 1;
        match self.settings.mode {
            MONO => {
                if self.held_count == STACK {
                    self.held.copy_within(1.., 0);
                    self.held_count -= 1;
                }
                self.held[self.held_count] = Held {key, pitch, velocity};
                self.held_count += 1;
                for voice in self.voices[1..].iter_mut() {
                    voice.release(&self.settings);
                }
                let string = self.string_for(pitch, false);
                let (open, pan) = (self.open(string), self.pan_of(string));
                let voice = &mut self.voices[0];
                if voice.active && voice.gate {
                    voice.glide_to(key, pitch, velocity, &self.settings);
                } else {
                    voice.start(key, pitch, velocity, string, open, pan, self.now, &self.settings);
                }
            }
            POLY => {
                let index = self.voices.iter().position(|voice| !voice.active)
                    .or_else(|| self.oldest(|voice| !voice.gate))
                    .or_else(|| self.oldest(|_| true))
                    .unwrap_or(0);
                let string = self.string_for(pitch, false);
                let (open, pan) = (self.open(string), self.pan_of(string));
                if self.voices[index].active && self.voices[index].gate {
                    self.voices[index].kill();
                }
                self.voices[index].start(key, pitch, velocity, string, open, pan, self.now, &self.settings);
            }
            _ => {
                let string = self.string_for(pitch, true);
                let (open, pan) = (self.open(string), self.pan_of(string));
                let voice = &mut self.voices[string];
                if voice.active && voice.gate {
                    voice.glide_to(key, pitch, velocity, &self.settings);
                } else {
                    voice.start(key, pitch, velocity, string, open, pan, self.now, &self.settings);
                }
            }
        }
    }

    fn oldest(&self, accept: impl Fn(&Voice) -> bool) -> Option<usize> {
        self.voices.iter().enumerate().filter(|(_, voice)| accept(voice))
            .min_by_key(|(_, voice)| voice.started).map(|(index, _)| index)
    }

    pub fn note_off(&mut self, key: u32) {
        if self.settings.mode == MONO {
            let Some(position) = self.held[..self.held_count].iter().position(|held| held.key == key) else {
                return;
            };
            self.held.copy_within(position + 1..self.held_count, position);
            self.held_count -= 1;
            if self.voices[0].key != key {
                return;
            }
            if self.held_count > 0 {
                let back = self.held[self.held_count - 1];
                self.voices[0].glide_to(back.key, back.pitch, back.velocity, &self.settings);
            } else {
                self.voices[0].release(&self.settings);
            }
            return;
        }
        for voice in &mut self.voices {
            if voice.key == key && voice.gate {
                voice.release(&self.settings);
            }
        }
    }

    pub fn release_all(&mut self) {
        self.held_count = 0;
        for voice in &mut self.voices {
            voice.release(&self.settings);
            voice.key = u32::MAX;
        }
    }

    fn configure_bodies(&mut self) {
        if !self.body_dirty {
            return;
        }
        self.body_dirty = false;
        let settings = &self.settings;
        for (side, body) in self.bodies.iter_mut().enumerate() {
            let spread = if side == 0 {BODY_SPREAD} else {-BODY_SPREAD};
            body.configure(settings.body as usize, settings.size, settings.resonance, settings.mute, spread * settings.width);
        }
    }

    fn broadcast(&self) {
        let slot = abi::broadcast_ptr(self.broadcast);
        if slot == 0 {
            return;
        }
        let values = unsafe {core::slice::from_raw_parts_mut(slot as *mut f32, BROADCAST_VALUES as usize)};
        for (index, voice) in self.voices.iter().enumerate() {
            values[index] = if voice.active {voice.level} else {0.0};
            values[VOICES + index] = if voice.active {voice.pitch} else {-1.0};
            values[2 * VOICES + index] = voice.string as f32;
        }
    }
}

pub fn handle(state: &mut State, event: &EventRecord) {
    if event.kind == EVENT_NOTE_ON {
        let pitch = state.tuned(event.pitch as f32) + event.cent / 100.0;
        state.note_on(event.id, pitch, event.velocity);
    } else if event.kind == EVENT_CHOKE {
        state.release_all();
    } else {
        state.note_off(event.id);
    }
}

#[inline]
fn soft_clip(input: f32) -> f32 {
    let magnitude = input.abs();
    if magnitude <= CLIP_KNEE {
        return input;
    }
    let bent = CLIP_KNEE + (1.0 - CLIP_KNEE) * libm::tanhf((magnitude - CLIP_KNEE) / (1.0 - CLIP_KNEE));
    bent.copysign(input)
}

#[inline]
fn dc_block(state: &mut (f32, f32), input: f32) -> f32 {
    let output = input - state.0 + 0.995 * state.1;
    *state = (input, output);
    output
}

pub fn render(state: &mut State, output: [&mut [f32]; 2]) {
    let [out_left, out_right] = output;
    let length = out_left.len().min(out_right.len());
    state.settings.base = abi::base_frequency();
    state.configure_bodies();
    let count = state.string_count();
    for string in 0..STRINGS {
        let open = state.open(string.min(count - 1));
        state.sympathetic[string].tune(open, state.settings.base);
    }
    let sympathy = state.settings.sympathetic;
    let mut done = 0;
    while done < length {
        let chunk = (length - done).min(SCRATCH);
        let mut left = [0.0f32; SCRATCH];
        let mut right = [0.0f32; SCRATCH];
        for voice in &mut state.voices {
            voice.render(&mut left[..chunk], &mut right[..chunk], &state.settings);
        }
        for sample in 0..chunk {
            let (body_left, body_right) = (state.bodies[0].tick(left[sample]), state.bodies[1].tick(right[sample]));
            let mut ringing = 0.0;
            if sympathy > 0.0 {
                let send = (body_left + body_right) * SYMPATHETIC_SEND;
                for string in &mut state.sympathetic[..count] {
                    ringing += string.tick(send);
                }
                ringing *= sympathy * SYMPATHETIC_GAIN;
            }
            left[sample] = dc_block(&mut state.dc[0], body_left + ringing);
            right[sample] = dc_block(&mut state.dc[1], body_right + ringing);
        }
        state.limiter.replace(&mut left, &mut right, 0, chunk);
        let gain = state.settings.gain;
        for sample in 0..chunk {
            out_left[done + sample] += soft_clip(left[sample]) * gain;
            out_right[done + sample] += soft_clip(right[sample]) * gain;
        }
        done += chunk;
    }
    state.broadcast();
}

pub fn apply_parameter(state: &mut State, index: usize, value: ParamValue) {
    if index == param::MODE {
        let mode = int_value(value, &MODE_MAPPING).clamp(0, 2);
        if mode != state.settings.mode {
            state.release_all();
            state.settings.mode = mode;
        }
        return;
    }
    if (param::STRING_1..param::STRING_1 + STRINGS).contains(&index) {
        state.settings.notes[index - param::STRING_1] = int_value(value, &NOTE_MAPPING).clamp(12, 96);
        return;
    }
    let settings = &mut state.settings;
    match index {
        param::STRINGS => settings.strings = int_value(value, &STRINGS_MAPPING).clamp(1, STRINGS as i32),
        param::MATERIAL => settings.material = int_value(value, &MATERIAL_MAPPING).clamp(0, 4),
        param::BODY => {
            settings.body = int_value(value, &BODY_MAPPING).clamp(0, BODY_COUNT as i32 - 1);
            state.body_dirty = true;
        }
        param::SIZE => {
            settings.size = float_value(value, &UNIPOLAR);
            state.body_dirty = true;
        }
        param::RESONANCE => {
            settings.resonance = float_value(value, &UNIPOLAR);
            state.body_dirty = true;
        }
        param::MUTE => {
            settings.mute = float_value(value, &UNIPOLAR);
            state.body_dirty = true;
        }
        param::WIDTH => {
            settings.width = float_value(value, &UNIPOLAR);
            state.body_dirty = true;
        }
        param::PRESSURE => settings.pressure = float_value(value, &UNIPOLAR),
        param::SPEED => settings.speed = float_value(value, &UNIPOLAR),
        param::POSITION => settings.position = float_value(value, &UNIPOLAR),
        param::ROSIN => settings.rosin = float_value(value, &UNIPOLAR),
        param::VELOCITY => settings.velocity = float_value(value, &UNIPOLAR),
        param::ATTACK => settings.attack = float_value(value, &ATTACK_MAPPING),
        param::RELEASE => settings.release = float_value(value, &RELEASE_MAPPING),
        param::ARTICULATION => settings.articulation = int_value(value, &ARTICULATION_MAPPING).clamp(0, 3),
        param::TREMOLO => settings.tremolo = float_value(value, &TREMOLO_MAPPING),
        param::BRIGHTNESS => settings.brightness = float_value(value, &UNIPOLAR),
        param::STIFFNESS => settings.stiffness = float_value(value, &UNIPOLAR),
        param::FINGER => settings.finger = float_value(value, &UNIPOLAR),
        param::RING => settings.ring = float_value(value, &UNIPOLAR),
        param::SYMPATHETIC => settings.sympathetic = float_value(value, &UNIPOLAR),
        param::VIBRATO => settings.vibrato = float_value(value, &UNIPOLAR),
        param::RATE => settings.rate = float_value(value, &RATE_MAPPING),
        param::DELAY => settings.delay = float_value(value, &DELAY_MAPPING),
        param::SLIDE => settings.slide = float_value(value, &UNIPOLAR),
        param::SCOOP => settings.scoop = float_value(value, &UNIPOLAR),
        param::DETUNE => settings.detune = float_value(value, &UNIPOLAR),
        param::VOLUME => settings.gain = dsp::db_to_gain(float_value(value, &VOLUME_MAPPING)),
        param::TUNING => settings.tuning = int_value(value, &TUNING_MAPPING).clamp(0, 6),
        param::ROOT => settings.root = int_value(value, &ROOT_MAPPING).clamp(0, 11),
        _ => {}
    }
}

pub struct Device;

impl Instrument for Device {
    type State = State;

    fn init(state: &mut State, sample_rate: f32) {
        state.init_in_place(sample_rate);
        for index in 0..param::COUNT {
            state.ids[index] = abi::bind_parameter(&[FIRST_FIELD + index as u16]);
        }
        state.broadcast = abi::bind_broadcast(&[0], BROADCAST_VALUES);
    }

    fn handle_event(state: &mut State, event: &EventRecord) {
        handle(state, event);
    }

    fn process_audio(state: &mut State, output: [&mut [f32]; 2], _block: &Block) {
        render(state, output);
    }

    fn parameter_changed(state: &mut State, id: u32, value: ParamValue) {
        if let Some(index) = state.ids.iter().position(|bound| *bound == id) {
            apply_parameter(state, index, value);
        }
    }

    fn reset(state: &mut State) {
        state.clear_runtime();
    }
}
