mod common;
use common::*;
use device_bogen::device::{self, param, State};

fn steady_pitch(signal: &[f32]) -> f32 {
    pitch(tail(signal, 0.4)).unwrap_or(0.0)
}

fn plain(patch: &Patch) -> Box<State> {
    let mut state = patched(patch);
    set(&mut state, param::VIBRATO, 0.0);
    set(&mut state, param::DETUNE, 0.0);
    state
}

#[test]
fn every_instrument_speaks_in_tune_across_its_range() {
    for patch in patches() {
        let (low, high) = patch.range;
        for note in [low, (low + high) / 2, high] {
            let mut state = plain(&patch);
            let rendered = hold(&mut state, note, 1.4);
            let expected = midi_hz(note) * 2.0f32.powf(state.tuned(note as f32) - note as f32).powf(1.0 / 12.0);
            let found = pitch(tail(&rendered, 0.5)).unwrap_or_else(|| panic!("{} {} is unpitched", patch.name, note));
            let off = cents(found, expected);
            assert!(off.abs() < 8.0, "{} note {} is {:.1} cents off", patch.name, note, off);
            let level = rms(tail(&rendered, 0.5));
            assert!(level > 0.02 && level < 0.3, "{} note {} level {}", patch.name, note, level);
        }
    }
}

#[test]
fn the_lowest_double_bass_note_fits_at_192_khz() {
    let mut state: Box<State> = unsafe {Box::new_zeroed().assume_init()};
    state.init_in_place(192_000.0);
    apply(&mut state, &patches().into_iter().find(|patch| patch.name == "double bass").unwrap());
    note_on(&mut state, 1, 28, 0.8);
    let (left, _) = render(&mut state, 96_000);
    assert!(left.iter().all(|value| value.is_finite()));
    assert!(rms(&left[48_000..]) > 0.01);
}

#[test]
fn bow_speed_sets_the_dynamics() {
    let level = |speed: f32| {
        let mut state = plain(&VIOLIN);
        set(&mut state, param::SPEED, speed);
        rms(tail(&hold(&mut state, 64, 1.0), 0.4))
    };
    assert!(level(0.9) > level(0.2) * 1.8, "fast {} slow {}", level(0.9), level(0.2));
}

#[test]
fn bow_pressure_is_live_on_a_held_note() {
    let mut state = plain(&VIOLIN);
    let before = hold(&mut state, 64, 1.0);
    set(&mut state, param::SPEED, 0.0);
    set(&mut state, param::PRESSURE, 1.0);
    let (left, right) = render(&mut state, 48_000);
    assert!(rms(tail(&mono(&left, &right), 0.3)) < rms(tail(&before, 0.3)) * 0.5);
}

#[test]
fn too_little_pressure_breaks_the_tone_and_enough_holds_the_fundamental() {
    let found = |pressure: f32| {
        let mut state = plain(&VIOLIN);
        set_int(&mut state, param::BODY, 0);
        set(&mut state, param::FINGER, 0.5);
        set(&mut state, param::PRESSURE, pressure);
        steady_pitch(&hold(&mut state, 74, 1.2))
    };
    assert!(cents(found(0.7), midi_hz(74)).abs() < 8.0);
    assert!(cents(found(0.0), midi_hz(74)).abs() > 600.0, "a feather-light bow plays a harmonic");
}

#[test]
fn bowing_near_the_bridge_is_brighter_than_over_the_fingerboard() {
    let brightness = |position: f32| {
        let mut state = plain(&VIOLIN);
        set(&mut state, param::POSITION, position);
        centroid(tail(&hold(&mut state, 62, 1.0), 0.2))
    };
    assert!(brightness(0.1) > brightness(0.9) * 1.2, "ponticello {} tasto {}", brightness(0.1), brightness(0.9));
}

#[test]
fn each_note_takes_the_string_a_player_would() {
    let state = plain(&VIOLIN);
    assert_eq!(state.string_for(55.0, true), 0);
    assert_eq!(state.string_for(64.0, true), 1);
    assert_eq!(state.string_for(69.0, true), 2);
    assert_eq!(state.string_for(90.0, true), 3);
    assert_eq!(state.string_for(40.0, true), 0, "below the lowest string it stays on the lowest");
}

#[test]
fn a_double_stop_sounds_on_two_strings() {
    let mut state = plain(&VIOLIN);
    note_on(&mut state, 1, 62, 0.8);
    note_on(&mut state, 2, 71, 0.8);
    render(&mut state, 24_000);
    assert_eq!(state.sounding(), 2);
    assert_eq!((state.voice(1).string, state.voice(2).string), (1, 2));
}

#[test]
fn a_second_note_on_a_busy_string_moves_to_the_next_lower_one() {
    let mut state = plain(&VIOLIN);
    note_on(&mut state, 1, 72, 0.8);
    note_on(&mut state, 2, 74, 0.8);
    assert_eq!((state.voice(2).key, state.voice(1).key), (1, 2));
}

#[test]
fn mono_slides_legato_on_one_bow() {
    let mut state = plain(&VIOLIN);
    set_int(&mut state, param::MODE, device::MONO);
    set(&mut state, param::SLIDE, 0.5);
    note_on(&mut state, 1, 69, 0.8);
    render(&mut state, 24_000);
    note_on(&mut state, 2, 74, 0.8);
    let (left, right) = render(&mut state, 72_000);
    assert_eq!(state.sounding(), 1);
    let rendered = mono(&left, &right);
    assert!(cents(steady_pitch(&rendered), midi_hz(74)).abs() < 8.0);
    note_off(&mut state, 2);
    let (left, right) = render(&mut state, 72_000);
    assert!(cents(steady_pitch(&mono(&left, &right)), midi_hz(69)).abs() < 8.0, "back to the held note");
}

#[test]
fn poly_plays_a_chord_on_free_voices() {
    let mut state = plain(&VIOLIN);
    set_int(&mut state, param::MODE, device::POLY);
    for (id, note) in [(1, 60), (2, 64), (3, 67), (4, 72)] {
        note_on(&mut state, id, note, 0.8);
    }
    render(&mut state, 12_000);
    assert_eq!(state.sounding(), 4);
}

#[test]
fn a_released_note_fades_and_frees_its_voice() {
    let mut state = plain(&VIOLIN);
    set(&mut state, param::SYMPATHETIC, 0.0);
    note_on(&mut state, 1, 64, 0.8);
    render(&mut state, 24_000);
    note_off(&mut state, 1);
    let (left, right) = render(&mut state, 96_000);
    assert_eq!(state.sounding(), 0);
    assert!(rms(tail(&mono(&left, &right), 0.2)) < 1.0e-4);
}

#[test]
fn an_open_string_rings_longer_than_a_stopped_one() {
    let ring = |note: u32| {
        let mut state = plain(&VIOLIN);
        set(&mut state, param::SYMPATHETIC, 0.0);
        hold(&mut state, note, 0.6);
        note_off(&mut state, 1);
        let (left, right) = render(&mut state, 24_000);
        rms(&mono(&left, &right)[12_000..])
    };
    assert!(ring(69) > ring(71) * 2.0, "open {} stopped {}", ring(69), ring(71));
}

#[test]
fn silence_after_reset() {
    let mut state = plain(&VIOLIN);
    hold(&mut state, 64, 0.3);
    <device::Device as abi::Instrument>::reset(&mut state);
    let (left, right) = render(&mut state, 4_800);
    assert_eq!(peak(&left).max(peak(&right)), 0.0);
}

#[test]
fn pizzicato_plucks_and_decays_without_a_bow() {
    let mut state = plain(&VIOLIN);
    set_int(&mut state, param::ARTICULATION, 3);
    let rendered = hold(&mut state, 67, 1.5);
    let early = rms(&rendered[2_400..9_600]);
    assert!(early > 0.02, "pluck {}", early);
    assert!(rms(tail(&rendered, 0.2)) < early * 0.3);
    let measured = pitch(&rendered[2_400..26_400]).unwrap();
    assert!(cents(measured, midi_hz(67)).abs() < 8.0, "pluck pitch {}", measured);
}

#[test]
fn spiccato_is_short_and_tremolo_pulses_at_its_rate() {
    let mut state = plain(&VIOLIN);
    set(&mut state, param::SYMPATHETIC, 0.0);
    set_int(&mut state, param::ARTICULATION, 2);
    let short = hold(&mut state, 67, 1.0);
    assert!(rms(tail(&short, 0.3)) < rms(&short[..9_600]) * 0.2);
    let mut state = plain(&VIOLIN);
    set_int(&mut state, param::ARTICULATION, 1);
    set(&mut state, param::TREMOLO, 6.0);
    let pulsing = hold(&mut state, 67, 2.0);
    let envelope: Vec<f32> = pulsing[48_000..].chunks(480).map(rms).collect();
    let dips = envelope.windows(3).filter(|window| window[1] < window[0] && window[1] < window[2] && window[1] < 0.6 * rms(&pulsing[48_000..])).count();
    assert!((5..=8).contains(&dips), "{} bow changes in one second at 6 strokes per second", dips);
}

#[test]
fn open_strings_ring_in_sympathy() {
    let after = |sympathy: f32| {
        let mut state = plain(&VIOLIN);
        set(&mut state, param::SYMPATHETIC, sympathy);
        hold(&mut state, 81, 0.6);
        note_off(&mut state, 1);
        let (left, right) = render(&mut state, 48_000);
        rms(&mono(&left, &right)[24_000..])
    };
    assert!(after(1.0) > after(0.0) * 3.0, "with {} without {}", after(1.0), after(0.0));
}

#[test]
fn vibrato_swings_the_pitch_and_scoop_slides_in_from_below() {
    let mut state = plain(&VIOLIN);
    set(&mut state, param::VIBRATO, 0.5);
    set(&mut state, param::DELAY, 0.0);
    set(&mut state, param::RATE, 2.0);
    let rendered = hold(&mut state, 69, 2.0);
    let swings: Vec<f32> = (0..8).filter_map(|index| pitch(&rendered[48_000 + index * 6_000..48_000 + index * 6_000 + 4_096]))
        .map(|found| cents(found, midi_hz(69))).collect();
    let spread = swings.iter().cloned().fold(f32::MIN, f32::max) - swings.iter().cloned().fold(f32::MAX, f32::min);
    assert!(spread > 40.0, "{:?}", swings);
    let mut state = plain(&VIOLIN);
    set(&mut state, param::SCOOP, 1.0);
    let rendered = hold(&mut state, 74, 1.0);
    assert!(cents(pitch(&rendered[2_400..6_496]).unwrap_or(1.0), midi_hz(74)) < -50.0);
    assert!(cents(steady_pitch(&rendered), midi_hz(74)).abs() < 8.0);
}

#[test]
fn maqam_rast_lowers_the_third_by_a_quarter_tone() {
    let mut state = plain(&VIOLIN);
    set_int(&mut state, param::TUNING, 4);
    set_int(&mut state, param::ROOT, 0);
    let found = steady_pitch(&hold(&mut state, 64, 1.2));
    assert!((cents(found, midi_hz(64)) + 50.0).abs() < 8.0);
}

#[test]
fn every_body_speaks_at_a_similar_level() {
    // a dense body favours some notes, so the level is the mean over a few
    let levels: Vec<f32> = (0..14).map(|body| {
        [57u32, 64, 69, 76].iter().map(|note| {
            let mut state = plain(&VIOLIN);
            set_int(&mut state, param::BODY, body);
            set(&mut state, param::SYMPATHETIC, 0.0);
            rms(tail(&hold(&mut state, *note, 1.0), 0.4))
        }).sum::<f32>() / 4.0
    }).collect();
    let (low, high) = (levels.iter().cloned().fold(f32::MAX, f32::min), levels.iter().cloned().fold(0.0, f32::max));
    assert!(high < low * 2.5, "{:?}", levels);
}

#[test]
fn random_extreme_settings_stay_bounded() {
    let mut seed = 12345u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16_777_216.0
    };
    for rate in [44_100.0f32, 192_000.0] {
        for _ in 0..12 {
            let mut state: Box<State> = unsafe {Box::new_zeroed().assume_init()};
            state.init_in_place(rate);
            for index in 0..param::COUNT {
                let value = next();
                match index {
                    param::MODE => set_int(&mut state, index, (value * 3.0) as i32),
                    param::STRINGS => set_int(&mut state, index, 1 + (value * 6.0) as i32),
                    index if (param::STRING_1..param::STRING_1 + 6).contains(&index) => set_int(&mut state, index, 12 + (value * 84.0) as i32),
                    param::MATERIAL | param::ARTICULATION => set_int(&mut state, index, (value * 5.0) as i32),
                    param::BODY => set_int(&mut state, index, (value * 14.0) as i32),
                    param::TUNING => set_int(&mut state, index, (value * 7.0) as i32),
                    param::ROOT => set_int(&mut state, index, (value * 12.0) as i32),
                    param::ATTACK | param::RELEASE | param::TREMOLO | param::RATE | param::DELAY | param::VOLUME => {}
                    _ => set(&mut state, index, if value < 0.3 {0.0} else if value > 0.7 {1.0} else {value})
                }
            }
            for (id, note) in [(1u32, 24u32), (2, 60), (3, 100), (4, 127)] {
                note_on(&mut state, id, note, next());
            }
            let (left, right) = render(&mut state, (0.5 * rate) as usize);
            assert!(left.iter().chain(right.iter()).all(|value| value.is_finite() && value.abs() <= 1.0));
        }
    }
}
