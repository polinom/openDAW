#![allow(dead_code)]
use abi::{EventRecord, ParamValue, EVENT_NOTE_OFF, EVENT_NOTE_ON};
use device_bogen::device::{self, param, State};

pub const RATE: f32 = 48_000.0;

pub const BLANK: EventRecord = EventRecord {position: 0.0, offset: 0, kind: 0, id: 0, pitch: 0, velocity: 0.0, cent: 0.0, duration: 0.0};

pub fn state() -> Box<State> {
    let mut state: Box<State> = unsafe {Box::new_zeroed().assume_init()};
    state.init_in_place(RATE);
    state
}

pub fn set(state: &mut State, index: usize, value: f32) {
    device::apply_parameter(state, index, ParamValue::Float(value));
}

pub fn set_int(state: &mut State, index: usize, value: i32) {
    device::apply_parameter(state, index, ParamValue::Int(value));
}

pub fn note_on(state: &mut State, id: u32, pitch: u32, velocity: f32) {
    device::handle(state, &EventRecord {kind: EVENT_NOTE_ON, id, pitch, velocity, ..BLANK});
}

pub fn note_off(state: &mut State, id: u32) {
    device::handle(state, &EventRecord {kind: EVENT_NOTE_OFF, id, ..BLANK});
}

pub fn render(state: &mut State, frames: usize) -> (Vec<f32>, Vec<f32>) {
    let mut left = vec![0.0f32; frames];
    let mut right = vec![0.0f32; frames];
    for (chunk_left, chunk_right) in left.chunks_mut(128).zip(right.chunks_mut(128)) {
        device::render(state, [chunk_left, chunk_right]);
    }
    (left, right)
}

pub fn rms(signal: &[f32]) -> f32 {
    (signal.iter().map(|value| value * value).sum::<f32>() / signal.len().max(1) as f32).sqrt()
}

pub fn peak(signal: &[f32]) -> f32 {
    signal.iter().fold(0.0f32, |peak, value| peak.max(value.abs()))
}

// YIN fundamental estimate in Hz, None for an unpitched signal
pub fn pitch(signal: &[f32]) -> Option<f32> {
    let window = 2048.min(signal.len() / 2);
    let max_lag = (RATE / 40.0) as usize;
    let max_lag = max_lag.min(signal.len() - window - 1);
    let mut difference = vec![0.0f64; max_lag];
    for lag in 1..max_lag {
        let mut sum = 0.0f64;
        for index in 0..window {
            let delta = (signal[index] - signal[index + lag]) as f64;
            sum += delta * delta;
        }
        difference[lag] = sum;
    }
    let mut running = 0.0;
    let mut normalized = vec![1.0f64; max_lag];
    for lag in 1..max_lag {
        running += difference[lag];
        normalized[lag] = difference[lag] * lag as f64 / running.max(1.0e-12);
    }
    let lag = (2..max_lag - 1).find(|lag| normalized[*lag] < 0.15 && normalized[*lag] <= normalized[*lag + 1])?;
    let (a, b, c) = (normalized[lag - 1], normalized[lag], normalized[lag + 1]);
    let shift = 0.5 * (a - c) / (a - 2.0 * b + c);
    Some(RATE / (lag as f64 + shift) as f32)
}

pub fn cents(measured: f32, expected: f32) -> f32 {
    1200.0 * (measured / expected).log2()
}

pub fn midi_hz(pitch: u32) -> f32 {
    440.0 * 2.0f32.powf((pitch as f32 - 69.0) / 12.0)
}

pub fn mono(left: &[f32], right: &[f32]) -> Vec<f32> {
    left.iter().zip(right.iter()).map(|(l, r)| 0.5 * (l + r)).collect()
}

pub fn tail(signal: &[f32], seconds: f32) -> &[f32] {
    &signal[signal.len() - (seconds * RATE) as usize..]
}

// plays one held note on a configured state, returns the mono render
pub fn hold(state: &mut State, note: u32, seconds: f32) -> Vec<f32> {
    note_on(state, 1, note, 0.8);
    let (left, right) = render(state, (seconds * RATE) as usize);
    mono(&left, &right)
}

pub fn centroid(signal: &[f32]) -> f32 {
    let size = 4096.min(signal.len());
    let mut weighted = 0.0f64;
    let mut total = 0.0f64;
    for bin in 1..size / 2 {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for index in 0..size {
            let angle = -2.0 * std::f64::consts::PI * (bin * index) as f64 / size as f64;
            let window = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * index as f64 / size as f64).cos();
            re += signal[index] as f64 * window * angle.cos();
            im += signal[index] as f64 * window * angle.sin();
        }
        let magnitude = (re * re + im * im).sqrt();
        weighted += magnitude * bin as f64 * RATE as f64 / size as f64;
        total += magnitude;
    }
    (weighted / total.max(1.0e-12)) as f32
}

pub struct Patch {
    pub name: &'static str,
    pub range: (u32, u32),
    pub mode: i32,
    pub notes: &'static [i32],
    pub material: i32,
    pub body: i32,
    pub pressure: f32,
    pub speed: f32,
    pub position: f32,
    pub brightness: f32,
    pub finger: f32,
    pub rosin: f32,
    pub sympathetic: f32,
    pub vibrato: f32,
    pub rate: f32,
    pub slide: f32,
    pub tuning: i32,
    pub root: i32
}

pub const VIOLIN: Patch = Patch {name: "violin", range: (55, 88), mode: 0, notes: &[55, 62, 69, 76], material: 0, body: 1, pressure: 0.55,
    speed: 0.5, position: 0.4, brightness: 0.55, finger: 0.1, rosin: 0.3, sympathetic: 0.25, vibrato: 0.25, rate: 5.5, slide: 0.2, tuning: 0, root: 0};

// mirrors docs/bogen-presets.md
pub fn patches() -> Vec<Patch> {
    vec![
        VIOLIN,
        Patch {name: "viola", range: (48, 81), notes: &[48, 55, 62, 69], body: 2, brightness: 0.5, ..VIOLIN},
        Patch {name: "cello", range: (36, 72), notes: &[36, 43, 50, 57], body: 3, position: 0.45, pressure: 0.6, vibrato: 0.22, rate: 5.2, ..VIOLIN},
        Patch {name: "double bass", range: (28, 60), notes: &[28, 33, 38, 43], body: 4, position: 0.45, pressure: 0.65, brightness: 0.45,
            vibrato: 0.15, rate: 4.8, ..VIOLIN},
        Patch {name: "viola da gamba", range: (38, 74), notes: &[38, 43, 48, 52, 57, 62], material: 1, body: 5, vibrato: 0.05, finger: 0.05, ..VIOLIN},
        Patch {name: "hardanger", range: (57, 88), notes: &[57, 64, 69, 76], sympathetic: 0.9, ..VIOLIN},
        Patch {name: "erhu", range: (62, 93), mode: 1, notes: &[62, 69], body: 6, finger: 0.7, brightness: 0.6, sympathetic: 0.0,
            vibrato: 0.45, rate: 6.0, slide: 0.45, ..VIOLIN},
        Patch {name: "gaohu", range: (67, 96), mode: 1, notes: &[67, 74], body: 7, finger: 0.7, brightness: 0.65, sympathetic: 0.0,
            vibrato: 0.4, rate: 6.5, slide: 0.4, ..VIOLIN},
        Patch {name: "zhonghu", range: (55, 84), mode: 1, notes: &[55, 62], body: 8, finger: 0.7, brightness: 0.5, sympathetic: 0.0,
            vibrato: 0.4, rate: 5.5, slide: 0.45, ..VIOLIN},
        Patch {name: "banhu", range: (69, 96), mode: 1, notes: &[69, 76], body: 9, finger: 0.6, brightness: 0.8, sympathetic: 0.0,
            vibrato: 0.35, rate: 6.5, slide: 0.35, ..VIOLIN},
        Patch {name: "morin khuur", range: (53, 81), mode: 1, notes: &[53, 58], material: 4, body: 10, finger: 0.5, rosin: 0.6,
            brightness: 0.45, sympathetic: 0.1, vibrato: 0.2, rate: 5.0, slide: 0.3, ..VIOLIN},
        Patch {name: "sarangi", range: (48, 79), mode: 1, notes: &[48, 55, 60], material: 1, body: 11, finger: 0.8, sympathetic: 0.8,
            vibrato: 0.3, rate: 5.0, slide: 0.5, ..VIOLIN},
        Patch {name: "kemenche", range: (62, 91), mode: 1, notes: &[62, 69, 74], material: 2, body: 12, finger: 0.8, brightness: 0.6,
            sympathetic: 0.1, vibrato: 0.35, rate: 6.5, slide: 0.3, tuning: 6, root: 2, ..VIOLIN},
        Patch {name: "rababa", range: (62, 81), mode: 1, notes: &[62], material: 4, body: 13, finger: 0.6, rosin: 0.6, sympathetic: 0.0,
            vibrato: 0.3, rate: 5.5, slide: 0.35, tuning: 4, root: 2, ..VIOLIN}
    ]
}

pub fn apply(state: &mut State, patch: &Patch) {
    set_int(state, param::MODE, patch.mode);
    set_int(state, param::STRINGS, patch.notes.len() as i32);
    for (index, note) in patch.notes.iter().enumerate() {
        set_int(state, param::STRING_1 + index, *note);
    }
    set_int(state, param::MATERIAL, patch.material);
    set_int(state, param::BODY, patch.body);
    set(state, param::PRESSURE, patch.pressure);
    set(state, param::SPEED, patch.speed);
    set(state, param::POSITION, patch.position);
    set(state, param::BRIGHTNESS, patch.brightness);
    set(state, param::FINGER, patch.finger);
    set(state, param::ROSIN, patch.rosin);
    set(state, param::SYMPATHETIC, patch.sympathetic);
    set(state, param::VIBRATO, patch.vibrato);
    set(state, param::RATE, patch.rate);
    set(state, param::SLIDE, patch.slide);
    set_int(state, param::TUNING, patch.tuning);
    set_int(state, param::ROOT, patch.root);
}

pub fn patched(patch: &Patch) -> Box<State> {
    let mut state = state();
    apply(&mut state, patch);
    state
}
