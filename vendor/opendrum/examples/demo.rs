//! Renders the demo: every Type alone, then stacked kits, `cargo run --release --example demo -- <file.wav>`.

use opendrum::common::Play;
use opendrum::layered_snare::{Kind, Layer, Noise, Pre, LayeredSnare, LayeredSnareParams, KINDS};
use std::io::Write;

const RATE: f32 = 48_000.0;

fn write(path: &str, left: &[f32], right: &[f32]) {
    let mut data = Vec::with_capacity(left.len() * 4);
    for (first, second) in left.iter().zip(right.iter()) {
        for value in [first, second] {data.extend_from_slice(&((value.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());}
    }
    let mut file = std::fs::File::create(path).unwrap();
    let mut header = Vec::new();
    header.extend_from_slice(b"RIFF");
    header.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    header.extend_from_slice(b"WAVEfmt ");
    for value in [16u32] {header.extend_from_slice(&value.to_le_bytes());}
    for value in [1u16, 2] {header.extend_from_slice(&value.to_le_bytes());}
    for value in [RATE as u32, RATE as u32 * 4] {header.extend_from_slice(&value.to_le_bytes());}
    for value in [4u16, 16] {header.extend_from_slice(&value.to_le_bytes());}
    header.extend_from_slice(b"data");
    header.extend_from_slice(&(data.len() as u32).to_le_bytes());
    file.write_all(&header).unwrap();
    file.write_all(&data).unwrap();
}

// plays `hits` (beat, velocity) at `bpm` for `beats` and appends it
fn play(params: &LayeredSnareParams, hits: &[(f32, f32)], beats: f32, bpm: f32, out: &mut (Vec<f32>, Vec<f32>)) {
    let mut engine = LayeredSnare::new(RATE);
    let beat = 60.0 / bpm;
    let frames = (beats * beat * RATE) as usize;
    let (mut left, mut right) = (vec![0.0; frames], vec![0.0; frames]);
    let (mut position, mut next) = (0, 0);
    while position < frames {
        let end = (position + 128).min(frames);
        while next < hits.len() && (hits[next].0 * beat * RATE) as usize <= position {
            engine.note_on(next as u32, hits[next].1, 0.0, params);
            next += 1;
        }
        engine.process_stereo(params, bpm, &mut left[position..end], &mut right[position..end]);
        position = end;
    }
    out.0.extend(left);
    out.1.extend(right);
}

fn alone(kind: Kind) -> LayeredSnareParams {
    LayeredSnareParams {punch: 0.2, clip: 0.0, room: 0.1,
        layers: [Layer::of(kind, 1.0), Layer::of(Kind::Nine, 0.0), Layer::of(Kind::Noise, 0.0)],
        ..LayeredSnareParams::default()}
}

// every layer of `params` with this pre-attack, Length in ms
fn lead(params: LayeredSnareParams, pre: Pre, sync: f32, length: f32, amount: f32, pre_tone: f32, curve: f32) -> LayeredSnareParams {
    LayeredSnareParams {layers: params.layers.map(|layer| Layer {pre, sync, length, amount, pre_tone, curve, ..layer}), ..params}
}

/// The kits of the demo, also listed in the README.
fn kits() -> Vec<(&'static str, LayeredSnareParams, f32, Vec<(f32, f32)>)> {
    let backbeat: Vec<(f32, f32)> = (0..4).flat_map(|bar| [(bar as f32 * 4.0 + 1.0, 1.0), (bar as f32 * 4.0 + 3.0, 0.9)]).collect();
    let halftime: Vec<(f32, f32)> = (0..4).map(|bar| (bar as f32 * 4.0 + 2.0, 1.0)).collect();
    let natural = LayeredSnareParams {punch: 0.2, clip: 0.0, room: 0.3,
        layers: [Layer {decay: 0.35, wires: 0.75, wire_decay: 0.3, snap: 0.5, strike: 0.7, ..Layer::of(Kind::Maple, 1.0)},
            Layer {decay: 0.5, wires: 0.0, snap: 0.0, level: 0.0, ..Layer::of(Kind::Brass, 0.0)},
            Layer::of(Kind::Noise, 0.0)], ..LayeredSnareParams::default()};
    let rimshot = LayeredSnareParams {punch: 0.4, clip: 0.3, room: 0.35,
        layers: [Layer {tune: 1.1, decay: 0.4, wires: 0.65, rim: 0.8, strike: 0.85, snap: 0.6, ..Layer::of(Kind::Brass, 1.0)},
            Layer {decay: 0.6, wires: 0.0, snap: 0.0, ..Layer::of(Kind::Steel, 0.35)}, Layer::of(Kind::Noise, 0.0)],
        ..LayeredSnareParams::default()};
    let smack = LayeredSnareParams {punch: 0.8, drive: 6.0, clip: 0.7, room: 0.35, width: 0.8,
        layers: [Layer {tune: 1.2, decay: 0.25, strike: 0.9, wires: 0.8, wire_decay: 0.3, snap: 0.7, rim: 0.5, ..Layer::of(Kind::Piccolo, 1.0)},
            Layer {tune: 0.9, bend: 12.0, decay: 0.2, wires: 0.0, snap: 0.3, position: 0.2, ..Layer::of(Kind::Nine, 0.7)},
            Layer {decay: 0.25, tone: 0.8, wires: 0.0, snap: 0.0, ..Layer::of(Kind::Noise, 0.6)}],
        ..LayeredSnareParams::default()};
    let riser = lead(smack, Pre::Riser, 5.0, 250.0, 0.5, 0.8, 0.5);
    let suck = lead(smack, Pre::Suck, 4.0, 250.0, 0.8, 0.6, 0.0);
    let smack = lead(smack, Pre::Reverse, 4.0, 250.0, 0.6, 0.7, 0.0);
    let junk = LayeredSnareParams {punch: 0.5, clip: 0.4, room: 0.25,
        layers: [Layer {decay: 0.3, wires: 0.5, tension: 0.2, snap: 0.5, ..Layer::of(Kind::Trash, 1.0)},
            Layer {tune: 0.8, decay: 0.6, wires: 0.0, snap: 0.2, ..Layer::of(Kind::Pipe, 0.5)},
            Layer {decay: 0.3, wires: 0.0, snap: 0.3, ..Layer::of(Kind::Bucket, 0.8)}], ..LayeredSnareParams::default()};
    let wood = LayeredSnareParams {punch: 0.3, clip: 0.0, room: 0.3,
        layers: [Layer {decay: 0.4, wires: 0.6, snap: 0.5, ..Layer::of(Kind::Cajon, 1.0)},
            Layer {decay: 0.3, wires: 0.0, snap: 0.4, ..Layer::of(Kind::Block, 0.4)},
            Layer {decay: 0.3, wires: 0.0, snap: 0.2, ..Layer::of(Kind::Plank, 0.5)}], ..LayeredSnareParams::default()};
    let flam = lead(natural, Pre::Flam, 0.0, 35.0, 0.7, 0.6, 0.0);
    let ruff = lead(LayeredSnareParams {play: Play::Poly,
        layers: [Layer {decay: 0.6, wires: 0.8, wire_decay: 0.45, tension: 0.3, ..Layer::of(Kind::Field, 1.0)},
            Layer::of(Kind::Nine, 0.0), Layer::of(Kind::Noise, 0.0)], ..natural}, Pre::Ruff, 0.0, 90.0, 0.8, 0.6, 0.0);
    let analog = LayeredSnareParams {punch: 0.5, clip: 0.3, room: 0.15,
        layers: [Layer {decay: 0.25, bend: 4.0, wires: 0.7, wire_decay: 0.2, wire_tone: 0.3, tension: 1.0, snap: 0.3, ..Layer::of(Kind::Eight, 1.0)},
            Layer::of(Kind::Nine, 0.0), Layer::of(Kind::Noise, 0.0)], ..LayeredSnareParams::default()};
    vec![
        ("default", LayeredSnareParams::default(), 100.0, backbeat.clone()),
        ("natural maple", natural, 100.0, backbeat.clone()),
        ("brass rimshot", rimshot, 100.0, backbeat.clone()),
        ("flam", flam, 100.0, backbeat.clone()),
        ("field ruff", ruff, 100.0, backbeat.clone()),
        ("808", analog, 100.0, backbeat.clone()),
        ("cajon, block and plank", wood, 100.0, backbeat.clone()),
        ("junkyard: trash can, pipe, bucket", junk, 100.0, backbeat),
        ("smack with reverse 1/8", smack, 140.0, halftime.clone()),
        ("smack with riser 1/4", riser, 140.0, halftime.clone()),
        ("smack with suck 1/8", suck, 140.0, halftime)
    ]
}

// each noise colour under a 909 body, then White swept in pitch and in width
fn noises(out: &mut (Vec<f32>, Vec<f32>)) {
    let base = |noise_type: Noise, pitch: f32, width: f32| LayeredSnareParams {punch: 0.3, clip: 0.2, room: 0.15,
        layers: [Layer {wires: 0.0, snap: 0.3, decay: 0.2, bend: 7.0, noise: 0.8, noise_type, noise_pitch: pitch,
            noise_width: width, noise_decay: 0.25, ..Layer::of(Kind::Nine, 1.0)},
            Layer::of(Kind::Nine, 0.0), Layer::of(Kind::Noise, 0.0)], ..LayeredSnareParams::default()};
    let hits = [(0.0, 1.0), (1.0, 0.9), (2.0, 1.0), (3.0, 0.9)];
    for index in 0..6 {
        eprintln!("{:6.1}s {:?}", out.0.len() as f32 / RATE, Noise::of(index as f32));
        play(&base(Noise::of(index as f32), 3000.0, 0.6), &hits, 4.0, 120.0, out);
    }
    eprintln!("{:6.1}s White pitch 500 to 10000 Hz, narrow", out.0.len() as f32 / RATE);
    for pitch in [500.0, 1000.0, 2000.0, 4000.0, 7000.0, 10000.0] {play(&base(Noise::White, pitch, 0.15), &[(0.0, 1.0)], 1.0, 120.0, out);}
    eprintln!("{:6.1}s White width 0 to 1 at 3000 Hz", out.0.len() as f32 / RATE);
    for width in [0.0, 0.25, 0.5, 0.75, 1.0] {play(&base(Noise::White, 3000.0, width), &[(0.0, 1.0)], 1.0, 120.0, out);}
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "demo.wav".into());
    let mut out = (Vec::new(), Vec::new());
    if std::env::args().nth(2).as_deref() == Some("noise") {
        noises(&mut out);
        write(&path, &out.0, &out.1);
        return;
    }
    let gap = |out: &mut (Vec<f32>, Vec<f32>)| {out.0.extend(vec![0.0; 24000]); out.1.extend(vec![0.0; 24000]);};
    for index in 0..KINDS {
        play(&alone(Kind::of(index as f32)), &[(0.0, 1.0), (1.0, 0.75)], 2.0, 120.0, &mut out);
    }
    gap(&mut out);
    for (name, params, bpm, hits) in kits() {
        eprintln!("{:6.1}s {name}", out.0.len() as f32 / RATE);
        play(&params, &hits, 16.0, bpm, &mut out);
        gap(&mut out);
    }
    write(&path, &out.0, &out.1);
}
