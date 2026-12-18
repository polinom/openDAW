mod common;
use common::*;
use device_bogen::device::{self, param, State};

// a phrase that touches every stage: bow in, a legato step, release and the ringing tail
fn phrase(adjust: &dyn Fn(&mut State)) -> Vec<f32> {
    let mut state = patched(&VIOLIN);
    set_int(&mut state, param::MODE, device::MONO);
    set_int(&mut state, param::STRINGS, 6);
    set(&mut state, param::VIBRATO, 0.3);
    set(&mut state, param::DELAY, 0.1);
    adjust(&mut state);
    note_on(&mut state, 1, 64, 0.8);
    let (mut left, mut right) = render(&mut state, 24_000);
    note_on(&mut state, 2, 67, 0.6);
    let (more_left, more_right) = render(&mut state, 24_000);
    left.extend(more_left);
    right.extend(more_right);
    note_off(&mut state, 1);
    note_off(&mut state, 2);
    let (more_left, more_right) = render(&mut state, 38_400);
    left.extend(more_left);
    right.extend(more_right);
    left.extend(right);
    left
}

fn difference(first: &[f32], second: &[f32]) -> f32 {
    let delta: Vec<f32> = first.iter().zip(second.iter()).map(|(a, b)| a - b).collect();
    rms(&delta) / rms(first).max(rms(second)).max(1.0e-9)
}

enum Value {
    Float(f32),
    Int(i32)
}

fn put(state: &mut State, index: usize, value: &Value) {
    match value {
        Value::Float(value) => set(state, index, *value),
        Value::Int(value) => set_int(state, index, *value)
    }
}

// (name, index, low, high, setup both renders need for the parameter to take part)
fn cases() -> Vec<(&'static str, usize, Value, Value, Option<(usize, i32)>)> {
    use Value::{Float as F, Int as I};
    let mut cases = vec![
        ("mode", param::MODE, I(1), I(0), None),
        ("strings", param::STRINGS, I(1), I(6), None),
        ("material", param::MATERIAL, I(0), I(4), None),
        ("body", param::BODY, I(0), I(13), None),
        ("size", param::SIZE, F(0.0), F(1.0), None),
        ("resonance", param::RESONANCE, F(0.0), F(1.0), None),
        ("pressure", param::PRESSURE, F(0.3), F(1.0), None),
        ("speed", param::SPEED, F(0.1), F(1.0), None),
        ("position", param::POSITION, F(0.0), F(1.0), None),
        ("rosin", param::ROSIN, F(0.0), F(1.0), None),
        ("velocity", param::VELOCITY, F(0.0), F(1.0), None),
        ("attack", param::ATTACK, F(0.003), F(1.0), None),
        ("release", param::RELEASE, F(0.01), F(2.0), None),
        ("articulation", param::ARTICULATION, I(0), I(3), None),
        ("tremolo", param::TREMOLO, F(2.0), F(20.0), Some((param::ARTICULATION, 1))),
        ("brightness", param::BRIGHTNESS, F(0.0), F(1.0), None),
        ("stiffness", param::STIFFNESS, F(0.0), F(1.0), None),
        ("finger", param::FINGER, F(0.0), F(1.0), None),
        ("ring", param::RING, F(0.0), F(1.0), None),
        ("sympathetic", param::SYMPATHETIC, F(0.0), F(1.0), None),
        ("vibrato", param::VIBRATO, F(0.0), F(1.0), None),
        ("rate", param::RATE, F(1.0), F(12.0), None),
        ("delay", param::DELAY, F(0.0), F(1.5), None),
        ("slide", param::SLIDE, F(0.0), F(1.0), None),
        ("scoop", param::SCOOP, F(0.0), F(1.0), None),
        ("mute", param::MUTE, F(0.0), F(1.0), None),
        ("detune", param::DETUNE, F(0.0), F(1.0), None),
        ("width", param::WIDTH, F(0.0), F(1.0), None),
        ("volume", param::VOLUME, F(-24.0), F(0.0), None),
        ("tuning", param::TUNING, I(0), I(1), None),
        ("root", param::ROOT, I(0), I(4), Some((param::TUNING, 1)))
    ];
    for string in 0..6 {
        let name = ["string1", "string2", "string3", "string4", "string5", "string6"][string];
        cases.push((name, param::STRING_1 + string, I(VIOLIN_SIX[string]), I(64), None));
    }
    cases
}

const VIOLIN_SIX: [i32; 6] = [55, 62, 69, 76, 81, 86];

#[test]
fn the_same_settings_render_the_same_samples() {
    assert_eq!(difference(&phrase(&|_| {}), &phrase(&|_| {})), 0.0);
}

#[test]
fn every_parameter_changes_the_sound() {
    let cases = cases();
    assert_eq!(cases.len(), param::COUNT, "every parameter has a case");
    let failed: Vec<String> = cases.iter().filter_map(|(name, index, low, high, setup)| {
        let render_with = |value: &Value| phrase(&|state: &mut State| {
            if let Some((other, setting)) = setup {
                set_int(state, *other, *setting);
            }
            put(state, *index, value);
        });
        let change = difference(&render_with(low), &render_with(high));
        if change < 0.02 {Some(format!("{} {:.4}", name, change))} else {None}
    }).collect();
    assert!(failed.is_empty(), "no effect: {:?}", failed);
}

// a held note where the parameter moves after the bow has settled, as a modulator or automation moves it
fn moved(index: usize, from: f32, to: f32, setup: Option<(usize, i32)>) -> f32 {
    let play = |target: f32| {
        let mut state = patched(&VIOLIN);
        set(&mut state, param::VIBRATO, 0.3);
        if let Some((other, setting)) = setup {
            set_int(&mut state, other, setting);
        }
        set(&mut state, index, from);
        note_on(&mut state, 1, 64, 0.4);
        render(&mut state, 14_400);
        set(&mut state, index, target);
        let (left, right) = render(&mut state, 24_000);
        let mut joined = left;
        joined.extend(right);
        joined
    };
    difference(&play(from), &play(to))
}

#[test]
fn continuous_parameters_act_on_a_sounding_note() {
    let live = [
        ("size", param::SIZE, 0.0, 1.0, None),
        ("resonance", param::RESONANCE, 0.0, 1.0, None),
        ("pressure", param::PRESSURE, 0.4, 0.9, None),
        ("speed", param::SPEED, 0.2, 0.9, None),
        ("position", param::POSITION, 0.1, 0.9, None),
        ("rosin", param::ROSIN, 0.0, 1.0, None),
        ("velocity", param::VELOCITY, 0.0, 1.0, None),
        ("tremolo", param::TREMOLO, 3.0, 20.0, Some((param::ARTICULATION, 1))),
        ("brightness", param::BRIGHTNESS, 0.1, 0.9, None),
        ("stiffness", param::STIFFNESS, 0.0, 1.0, None),
        ("finger", param::FINGER, 0.0, 1.0, None),
        ("sympathetic", param::SYMPATHETIC, 0.0, 1.0, None),
        ("vibrato", param::VIBRATO, 0.0, 1.0, None),
        ("rate", param::RATE, 2.0, 10.0, None),
        ("delay", param::DELAY, 2.0, 0.0, None),
        ("mute", param::MUTE, 0.0, 1.0, None),
        ("detune", param::DETUNE, 0.0, 1.0, None),
        ("width", param::WIDTH, 0.0, 1.0, None),
        ("volume", param::VOLUME, -12.0, 0.0, None)
    ];
    let failed: Vec<String> = live.iter().filter_map(|(name, index, from, to, setup)| {
        let change = moved(*index, *from, *to, *setup);
        if change < 0.02 {Some(format!("{} {:.4}", name, change))} else {None}
    }).collect();
    assert!(failed.is_empty(), "frozen while a note sounds: {:?}", failed);
}

#[test]
fn the_mute_darkens_and_quietens() {
    for body in [0, 1, 3] {
        let measure = |mute: f32| {
            let mut state = patched(&VIOLIN);
            set_int(&mut state, param::BODY, body);
            set(&mut state, param::MUTE, mute);
            let rendered = hold(&mut state, 69, 1.0);
            (rms(tail(&rendered, 0.4)), centroid(tail(&rendered, 0.2)))
        };
        let ((open_level, open_centroid), (muted_level, muted_centroid)) = (measure(0.0), measure(1.0));
        assert!(muted_level < open_level * 0.75, "body {} level open {} muted {}", body, open_level, muted_level);
        assert!(muted_centroid < open_centroid * 0.9, "body {} centroid open {} muted {}", body, open_centroid, muted_centroid);
    }
}

#[test]
fn brightness_raises_the_spectrum() {
    let centre = |brightness: f32| {
        let mut state = patched(&VIOLIN);
        set(&mut state, param::BRIGHTNESS, brightness);
        centroid(tail(&hold(&mut state, 64, 1.0), 0.2))
    };
    assert!(centre(1.0) > centre(0.0) * 1.15, "bright {} dull {}", centre(1.0), centre(0.0));
}

#[test]
fn volume_scales_the_output_exactly() {
    let level = |volume: f32| {
        let mut state = patched(&VIOLIN);
        set(&mut state, param::VOLUME, volume);
        rms(&hold(&mut state, 64, 0.5))
    };
    let ratio = level(-18.0) / level(-6.0);
    assert!((ratio - 0.2512).abs() < 0.005, "-12 dB gives {}", ratio);
}

#[test]
fn a_slow_attack_bites_in_later() {
    let onset = |attack: f32| {
        let mut state = patched(&VIOLIN);
        set(&mut state, param::ATTACK, attack);
        let rendered = hold(&mut state, 64, 0.6);
        rms(&rendered[..2_400]) / rms(tail(&rendered, 0.2))
    };
    assert!(onset(0.8) < onset(0.01) * 0.5, "slow {} fast {}", onset(0.8), onset(0.01));
}

#[test]
fn a_long_release_lifts_the_bow_slowly() {
    let after = |release: f32| {
        let mut state = patched(&VIOLIN);
        set(&mut state, param::SYMPATHETIC, 0.0);
        set(&mut state, param::RING, 0.0);
        set(&mut state, param::RELEASE, release);
        hold(&mut state, 64, 0.5);
        note_off(&mut state, 1);
        let (left, right) = render(&mut state, 9_600);
        rms(&mono(&left, &right)[4_800..])
    };
    assert!(after(1.5) > after(0.02) * 3.0, "long {} short {}", after(1.5), after(0.02));
}

#[test]
fn width_spreads_the_strings_and_the_body() {
    let side = |width: f32| {
        let mut state = patched(&VIOLIN);
        set(&mut state, param::WIDTH, width);
        note_on(&mut state, 1, 62, 0.8);
        note_on(&mut state, 2, 76, 0.8);
        let (left, right) = render(&mut state, 36_000);
        let difference: Vec<f32> = left.iter().zip(right.iter()).map(|(l, r)| l - r).collect();
        rms(&difference[12_000..]) / rms(&mono(&left, &right)[12_000..])
    };
    assert!(side(1.0) > side(0.0) * 2.0, "wide {} narrow {}", side(1.0), side(0.0));
}

#[test]
fn stiffness_moves_on_a_held_note() {
    assert!(moved(param::STIFFNESS, 0.0, 1.0, None) > 0.02);
}

fn band(signal: &[f32], frequencies: impl Iterator<Item = f32>) -> f32 {
    let levels: Vec<f32> = frequencies.map(|frequency| {
        let omega = 2.0 * std::f64::consts::PI * frequency as f64 / RATE as f64;
        let (mut first, mut second) = (0.0f64, 0.0f64);
        for (index, sample) in signal.iter().enumerate() {
            let window = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * index as f64 / signal.len() as f64).cos();
            let next = *sample as f64 * window + 2.0 * omega.cos() * first - second;
            second = first;
            first = next;
        }
        (first * first + second * second - 2.0 * omega.cos() * first * second) as f32
    }).collect();
    (levels.iter().sum::<f32>() / levels.len().max(1) as f32).sqrt()
}

// the rosin noise darkens with the string, so a dark tone does not turn into a breathy one
#[test]
fn a_dark_string_keeps_its_rosin_noise_under_the_partials() {
    for body in [0, 1] {
        let mut state = patched(&VIOLIN);
        set(&mut state, param::VIBRATO, 0.0);
        set(&mut state, param::DETUNE, 0.0);
        set_int(&mut state, param::BODY, body);
        set(&mut state, param::BRIGHTNESS, 0.0);
        let rendered = hold(&mut state, 64, 1.5);
        let window = &rendered[48_000..56_192];
        let fundamental = pitch(window).unwrap();
        let upper = |offset: f32| (1..60).map(move |partial| fundamental * (partial as f32 + offset)).filter(|frequency| *frequency > 3000.0 && *frequency < 12000.0);
        let margin = 20.0 * (band(window, upper(0.0)) / band(window, upper(0.5))).log10();
        assert!(margin > 20.0, "body {} noise only {:.1} dB under the upper partials", body, margin);
    }
}

// Noise 0 is a clean bow, and the knob raises the rosin crackle between the partials
#[test]
fn noise_zero_is_a_clean_bow() {
    let floor = |noise: f32| {
        let mut state = patched(&VIOLIN);
        set(&mut state, param::VIBRATO, 0.0);
        set(&mut state, param::DETUNE, 0.0);
        set(&mut state, param::ROSIN, noise);
        let rendered = hold(&mut state, 64, 1.5);
        let window = &rendered[48_000..56_192];
        let fundamental = pitch(window).unwrap();
        let partials = band(window, (1..30).map(|partial| fundamental * partial as f32));
        let between = band(window, (1..30).map(|partial| fundamental * (partial as f32 + 0.5)));
        20.0 * (partials / between).log10()
    };
    let (clean, some, full) = (floor(0.0), floor(0.3), floor(1.0));
    assert!(clean > some + 10.0 && some > full + 5.0, "noise 0: {:.1} dB, 0.3: {:.1} dB, 1: {:.1} dB under", clean, some, full);
}
