use libm::{cosf, expf, log2f, powf, sinf, sqrtf};

const PI: f32 = core::f32::consts::PI;
pub const MAX_MODES: usize = 72;
const DENSE: usize = 60;
// modes get denser toward the top, as on a plate
const WARP: f32 = 0.55;
const DENSE_LOW: f32 = 180.0;
const DENSE_HIGH: f32 = 12000.0;
// the upper plate region that keeps the top partials alive
const SHELF: f32 = 0.4;
const ANCHOR_TOP: f32 = 620.0;
// octaves of the gaussian that spreads each table mode into the spectral envelope
const ENVELOPE_WIDTH: f32 = 0.45;
const LOUDNESS: f32 = 1.2;
const DRY: f32 = 0.06;
// the signature air and wood modes stand out of the dense field
const ANCHOR_GAIN: f32 = 2.5;
// a full practice mute takes about 7 dB off
const MUTE_DROP: f32 = 0.55;
// without a body the mute closes a low-pass from MUTE_OPEN down to MUTE_CLOSED Hz
const MUTE_OPEN: f32 = 20000.0;
const MUTE_CLOSED: f32 = 2000.0;

// WASM CONTRACT: the order mirrors the Body labels in schema.json
pub const BODY_NAMES: [&str; 14] = ["None", "Violin", "Viola", "Cello", "Double Bass", "Viol", "Erhu", "Gaohu", "Zhonghu",
    "Banhu", "Morin Khuur", "Sarangi", "Kemenche", "Rebab"];
pub const BODY_COUNT: usize = BODY_NAMES.len();
// level trims measured with violin notes, so every body speaks at a similar level
const TRIM: [f32; BODY_COUNT] = [1.0, 0.78, 0.61, 1.1, 1.44, 1.07, 1.16, 1.18, 1.1, 1.28, 1.99, 1.0, 0.85, 0.81];

// (frequency Hz, T60 seconds, gain): the low ones are kept as modes, all of them shape the dense envelope
const MODES: [&[(f32, f32, f32)]; BODY_COUNT] = [
    &[],
    &[(275.0, 0.09, 1.0), (405.0, 0.06, 0.45), (460.0, 0.05, 1.0), (540.0, 0.05, 1.1), (700.0, 0.04, 0.5), (850.0, 0.035, 0.5),
        (1000.0, 0.03, 0.45), (1350.0, 0.025, 0.5), (1800.0, 0.02, 0.45), (2450.0, 0.008, 1.2), (3000.0, 0.008, 0.9), (4200.0, 0.006, 0.4)],
    &[(225.0, 0.1, 1.0), (330.0, 0.07, 0.5), (375.0, 0.06, 0.9), (440.0, 0.05, 1.0), (580.0, 0.04, 0.5), (720.0, 0.035, 0.45),
        (850.0, 0.03, 0.4), (1150.0, 0.025, 0.45), (1550.0, 0.02, 0.4), (2050.0, 0.008, 1.0), (2600.0, 0.008, 0.7), (3600.0, 0.006, 0.3)],
    &[(98.0, 0.14, 1.0), (145.0, 0.1, 0.7), (185.0, 0.08, 1.0), (220.0, 0.07, 0.9), (300.0, 0.05, 0.6), (410.0, 0.04, 0.5),
        (560.0, 0.035, 0.45), (780.0, 0.03, 0.4), (1100.0, 0.02, 0.35), (1500.0, 0.01, 0.8), (2100.0, 0.008, 0.5), (3000.0, 0.006, 0.2)],
    &[(58.0, 0.18, 1.0), (98.0, 0.12, 0.8), (125.0, 0.1, 0.9), (165.0, 0.08, 0.7), (240.0, 0.06, 0.5), (340.0, 0.05, 0.45),
        (480.0, 0.04, 0.4), (700.0, 0.03, 0.35), (980.0, 0.02, 0.3), (1300.0, 0.01, 0.6), (1850.0, 0.008, 0.35), (2600.0, 0.006, 0.15)],
    &[(130.0, 0.12, 0.8), (210.0, 0.09, 1.0), (290.0, 0.07, 0.8), (400.0, 0.05, 0.7), (600.0, 0.04, 0.7), (900.0, 0.03, 0.6),
        (1300.0, 0.025, 0.6), (2000.0, 0.012, 0.8), (2800.0, 0.008, 0.6), (3800.0, 0.006, 0.3)],
    &[(330.0, 0.05, 0.5), (520.0, 0.09, 1.0), (780.0, 0.07, 0.8), (1050.0, 0.07, 1.0), (1400.0, 0.06, 0.9), (1900.0, 0.05, 1.0),
        (2600.0, 0.035, 0.8), (3500.0, 0.025, 0.55), (4800.0, 0.015, 0.3)],
    &[(450.0, 0.05, 0.5), (700.0, 0.08, 1.0), (1020.0, 0.07, 0.8), (1380.0, 0.06, 1.0), (1850.0, 0.05, 0.9), (2500.0, 0.04, 1.0),
        (3300.0, 0.03, 0.8), (4400.0, 0.02, 0.5), (5800.0, 0.012, 0.25)],
    &[(240.0, 0.06, 0.6), (380.0, 0.1, 1.0), (580.0, 0.08, 0.8), (790.0, 0.07, 1.0), (1050.0, 0.06, 0.8), (1450.0, 0.05, 0.9),
        (2000.0, 0.035, 0.7), (2700.0, 0.025, 0.45), (3700.0, 0.015, 0.25)],
    &[(500.0, 0.04, 0.6), (900.0, 0.035, 0.8), (1400.0, 0.03, 1.0), (2100.0, 0.025, 1.1), (3000.0, 0.02, 1.0), (4200.0, 0.015, 0.7),
        (5600.0, 0.01, 0.4)],
    &[(120.0, 0.12, 0.9), (200.0, 0.09, 1.0), (280.0, 0.07, 0.8), (380.0, 0.06, 0.7), (520.0, 0.05, 0.6), (750.0, 0.04, 0.5),
        (1100.0, 0.03, 0.45), (1600.0, 0.02, 0.4), (2300.0, 0.012, 0.3)],
    &[(230.0, 0.1, 0.8), (380.0, 0.09, 1.0), (560.0, 0.08, 0.9), (800.0, 0.07, 0.8), (1100.0, 0.06, 0.8), (1600.0, 0.05, 0.8),
        (2300.0, 0.035, 0.7), (3200.0, 0.025, 0.5), (4400.0, 0.015, 0.3)],
    &[(420.0, 0.07, 0.9), (650.0, 0.06, 1.0), (900.0, 0.05, 0.9), (1300.0, 0.04, 0.9), (1900.0, 0.03, 0.9), (2700.0, 0.02, 0.8),
        (3600.0, 0.012, 0.5)],
    &[(350.0, 0.08, 0.9), (600.0, 0.07, 1.0), (950.0, 0.06, 0.9), (1400.0, 0.05, 0.9), (2000.0, 0.035, 0.8), (3000.0, 0.02, 0.6),
        (4200.0, 0.012, 0.3)]
];

#[derive(Clone, Copy)]
struct Mode {
    a1: f32,
    a2: f32,
    b0: f32,
    y1: f32,
    y2: f32
}

pub struct Body {
    modes: [Mode; MAX_MODES],
    count: usize,
    x1: f32,
    x2: f32,
    dry: f32,
    darken: f32,
    darkened: f32,
    sample_rate: f32
}

#[inline]
fn random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / 16777216.0
}

fn envelope(table: &[(f32, f32, f32)], frequency: f32, scale: f32) -> f32 {
    let mut sum = 0.1;
    for &(center, _, gain) in table {
        let octaves = log2f(frequency / (center * scale)) / ENVELOPE_WIDTH;
        sum += gain * expf(-0.5 * octaves * octaves);
    }
    let top = table.last().map(|mode| mode.0 * scale).unwrap_or(DENSE_HIGH);
    sum += SHELF * (log2f(frequency / (top * 0.35)) * 0.8).clamp(0.0, 1.0);
    let over = (frequency / top).max(1.0);
    sum / powf(over, 0.7)
}

impl Body {
    pub fn init(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate;
        self.clear();
    }

    pub fn clear(&mut self) {
        for mode in &mut self.modes {
            mode.y1 = 0.0;
            mode.y2 = 0.0;
        }
        self.x1 = 0.0;
        self.x2 = 0.0;
        self.darkened = 0.0;
    }

    fn add(&mut self, frequency: f32, t60: f32, gain: f32) {
        if frequency >= 0.45 * self.sample_rate || self.count == MAX_MODES {
            return;
        }
        let radius = expf(-6.91 / (t60 * self.sample_rate));
        let omega = 2.0 * PI * frequency / self.sample_rate;
        let mode = &mut self.modes[self.count];
        mode.a1 = 2.0 * radius * cosf(omega);
        mode.a2 = radius * radius;
        mode.b0 = (1.0 - radius * radius) * 0.5 * gain;
        self.count += 1;
    }

    // pink weighted rms of the wet response from 100 Hz to 8 kHz
    fn loudness(&self) -> f32 {
        let points = 96;
        let mut sum = 0.0;
        for point in 0..points {
            let frequency = 100.0 * powf(80.0, point as f32 / (points - 1) as f32);
            let omega = 2.0 * PI * frequency / self.sample_rate;
            let (c1, s1, c2, s2) = (cosf(omega), sinf(omega), cosf(2.0 * omega), sinf(2.0 * omega));
            let (mut real, mut imaginary) = (0.0f32, 0.0f32);
            for mode in &self.modes[..self.count] {
                let (nr, ni) = (mode.b0 * (1.0 - c2), mode.b0 * s2);
                let (dr, di) = (1.0 - mode.a1 * c1 + mode.a2 * c2, mode.a1 * s1 - mode.a2 * s2);
                let denominator = dr * dr + di * di;
                real += (nr * dr + ni * di) / denominator;
                imaginary += (ni * dr - nr * di) / denominator;
            }
            sum += real * real + imaginary * imaginary;
        }
        sqrtf(sum / points as f32)
    }

    // `spread` detunes the dense modes a little for the other ear
    pub fn configure(&mut self, index: usize, size: f32, resonance: f32, mute: f32, spread: f32) {
        let index = index.min(BODY_COUNT - 1);
        let table = MODES[index];
        self.count = 0;
        let quieter = 1.0 - MUTE_DROP * mute.clamp(0.0, 1.0);
        self.darken = 1.0;
        if table.is_empty() {
            self.dry = quieter;
            let cutoff = MUTE_OPEN * powf(MUTE_CLOSED / MUTE_OPEN, mute.clamp(0.0, 1.0));
            self.darken = 1.0 - expf(-2.0 * PI * cutoff / self.sample_rate);
            return;
        }
        let scale = powf(2.0, (0.5 - size.clamp(0.0, 1.0)) * 1.4);
        let ring = powf(2.0, (resonance.clamp(0.0, 1.0) - 0.5) * 2.0);
        let mute = mute.clamp(0.0, 1.0);
        let damp = |frequency: f32| 1.0 - mute * ((frequency - 600.0) / 2000.0).clamp(0.0, 0.9);
        let top = table[0].0 * scale;
        for &(frequency, t60, gain) in table {
            let frequency = frequency * scale;
            if frequency <= ANCHOR_TOP * scale.max(1.0) || frequency <= top {
                self.add(frequency, t60 * ring, ANCHOR_GAIN * gain * damp(frequency));
            }
        }
        let mut seed = 0x2545_f491u32.wrapping_mul(index as u32 + 7);
        let (low, high) = (powf(DENSE_LOW, WARP), powf(DENSE_HIGH, WARP));
        for mode in 0..DENSE {
            let jitter = random(&mut seed) - 0.5;
            let side = random(&mut seed) - 0.5;
            let place = low + (high - low) * (mode as f32 + 0.5 + 0.8 * jitter) / DENSE as f32;
            let frequency = powf(place, 1.0 / WARP) * scale * (1.0 + 2.0 * spread * side);
            let quality = (0.6 + 0.8 * random(&mut seed)) * 40.0 * powf(300.0 / frequency, 0.4);
            let sign = if random(&mut seed) < 0.5 {-1.0} else {1.0};
            let gain = sign * (0.3 + 0.7 * random(&mut seed)) * envelope(table, frequency, scale) * damp(frequency);
            self.add(frequency, 2.2 * quality * ring / frequency, gain);
        }
        let loudness = self.loudness().max(1.0e-6);
        let wet = LOUDNESS * TRIM[index] * quieter / loudness;
        for mode in &mut self.modes[..self.count] {
            mode.b0 *= wet;
        }
        self.dry = DRY * (1.0 - resonance.clamp(0.0, 1.0)) * quieter;
    }

    #[inline]
    pub fn tick(&mut self, input: f32) -> f32 {
        let drive = input - self.x2;
        self.x2 = self.x1;
        self.x1 = input;
        let mut sum = input * self.dry;
        for mode in &mut self.modes[..self.count] {
            let output = mode.b0 * drive + mode.a1 * mode.y1 - mode.a2 * mode.y2;
            mode.y2 = mode.y1;
            mode.y1 = output;
            sum += output;
        }
        if self.darken < 1.0 {
            self.darkened += self.darken * (sum - self.darkened);
            return self.darkened;
        }
        sum
    }
}
