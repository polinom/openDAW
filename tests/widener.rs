//! Weite's DSP: mono-safety at every setting, and what Width, Low Bypass and Mono do.

use polinom_weite::widener::Widener;

const SR: f32 = 48_000.0;

fn widener(width: f32, bypass: f32, mono: bool) -> Box<Widener> {
    let mut widener: Box<Widener> = unsafe { Box::new(std::mem::zeroed()) };
    widener.init(SR);
    widener.set_width(width);
    widener.set_bypass(bypass);
    widener.set_mono(mono);
    widener
}

fn noise(frames: usize, seed: u32) -> Vec<f32> {
    let mut state = seed;
    (0..frames).map(|_| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        (state as f32 / u32::MAX as f32) * 2.0 - 1.0
    }).collect()
}

fn sine(frames: usize, hz: f32) -> Vec<f32> {
    (0..frames).map(|index| (std::f32::consts::TAU * hz * index as f32 / SR).sin() * 0.5).collect()
}

fn run(widener: &mut Widener, left: &[f32], right: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let frames = left.len();
    let (mut out_left, mut out_right) = (vec![0.0; frames], vec![0.0; frames]);
    for start in (0..frames).step_by(128) {
        widener.process(left, right, &mut out_left, &mut out_right, start, (start + 128).min(frames));
    }
    (out_left, out_right)
}

fn correlation(left: &[f32], right: &[f32]) -> f32 {
    let (mut lr, mut ll, mut rr) = (0.0f64, 0.0f64, 0.0f64);
    for (l, r) in left.iter().zip(right) {
        lr += (*l * *r) as f64;
        ll += (*l * *l) as f64;
        rr += (*r * *r) as f64;
    }
    (lr / (ll * rr).sqrt()) as f32
}

#[test]
fn the_mono_sum_is_the_input_at_any_setting() {
    let left = noise(SR as usize, 1);
    let right: Vec<f32> = noise(SR as usize, 2).iter().zip(&left).map(|(noise, left)| 0.7 * left + 0.3 * noise).collect();
    for width in [0.0, 0.3, 1.0, 1.4, 2.0] {
        for bypass in [20.0, 200.0, 2_000.0, 20_000.0] {
            let (out_left, out_right) = run(&mut widener(width, bypass, false), &left, &right);
            for index in 0..left.len() {
                let error = (out_left[index] + out_right[index]) - (left[index] + right[index]);
                assert!(error.abs() < 1.0e-5, "width {width} bypass {bypass} frame {index}: {error}");
            }
        }
    }
}

#[test]
fn zero_width_leaves_the_input_as_it_is() {
    let (left, right) = (noise(8_192, 3), noise(8_192, 4));
    let (out_left, out_right) = run(&mut widener(0.0, 200.0, false), &left, &right);
    assert_eq!(out_left, left);
    assert_eq!(out_right, right);
}

#[test]
fn more_width_is_less_correlated() {
    let mono = noise(SR as usize * 2, 5);
    let skip = SR as usize / 2;
    let correlations: Vec<f32> = [0.0, 0.5, 1.0, 1.5, 2.0].iter().map(|width| {
        let (left, right) = run(&mut widener(*width, 20.0, false), &mono, &mono);
        correlation(&left[skip..], &right[skip..])
    }).collect();
    assert!((correlations[0] - 1.0).abs() < 1.0e-6);
    for pair in correlations.windows(2) {
        assert!(pair[1] < pair[0] - 0.05, "{correlations:?}");
    }
    assert!(correlations[2] < 0.5 && correlations[2] > 0.15, "full stereo at 100 %: {correlations:?}");
    assert!(correlations[4] > -0.1 && correlations[4] < 0.15, "200 % near decorrelated: {correlations:?}");
}

#[test]
fn low_bypass_keeps_the_bass_centred() {
    let bass = sine(SR as usize, 60.0);
    let skip = SR as usize / 2;
    let (left, right) = run(&mut widener(2.0, 300.0, false), &bass, &bass);
    let side: f32 = left[skip..].iter().zip(&right[skip..]).map(|(l, r)| (l - r).abs()).fold(0.0, f32::max);
    assert!(side < 0.01, "60 Hz side {side}");
    let tone = sine(SR as usize, 3_000.0);
    let (left, right) = run(&mut widener(1.0, 300.0, false), &tone, &tone);
    let side: f32 = left[skip..].iter().zip(&right[skip..]).map(|(l, r)| (l - r).abs()).fold(0.0, f32::max);
    assert!(side > 0.1, "3 kHz side {side}");
}

#[test]
fn mono_plays_the_mono_sum_on_both_sides() {
    let (left, right) = (noise(SR as usize, 6), noise(SR as usize, 7));
    let (out_left, out_right) = run(&mut widener(2.0, 20.0, true), &left, &right);
    for index in 0..left.len() {
        let mid = 0.5 * (left[index] + right[index]);
        assert!((out_left[index] - mid).abs() < 1.0e-6 && (out_right[index] - mid).abs() < 1.0e-6);
    }
}

#[test]
fn width_changes_glide() {
    let mono = noise(SR as usize, 8);
    let mut widener = widener(0.0, 20.0, false);
    let frames = mono.len();
    let (mut left, mut right) = (vec![0.0; frames], vec![0.0; frames]);
    widener.process(&mono, &mono, &mut left, &mut right, 0, 4_800);
    widener.set_width(2.0);
    widener.process(&mono, &mono, &mut left, &mut right, 4_800, frames);
    let jump = (left[4_800] - right[4_800]).abs();
    assert!(jump < 0.05, "side right after the change {jump}");
}

#[test]
fn every_sample_rate_up_to_192k_stays_finite() {
    for sample_rate in [22_050.0, 44_100.0, 96_000.0, 192_000.0, 384_000.0] {
        let mut widener: Box<Widener> = unsafe { Box::new(std::mem::zeroed()) };
        widener.init(sample_rate);
        widener.set_width(2.0);
        widener.set_bypass(20.0);
        let mono = noise(16_384, 9);
        let (left, right) = run(&mut widener, &mono, &mono);
        assert!(left.iter().chain(&right).all(|value| value.is_finite() && value.abs() < 8.0));
    }
}
