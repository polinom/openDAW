//! Renders Layered Snare hits to 48 kHz stereo WAV files: `cargo run --release --example render -- <dir>`.

use opendrum::common::Play;
use opendrum::layered_snare::{Kind, Layer, Pre, LayeredSnare, LayeredSnareParams, KINDS};
use std::io::Write;

const RATE: f32 = 48_000.0;

fn write(path: &str, left: &[f32], right: &[f32]) {
    let mut data = Vec::with_capacity(left.len() * 4);
    for (first, second) in left.iter().zip(right.iter()) {
        for value in [first, second] {
            data.extend_from_slice(&((value.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        }
    }
    let mut file = std::fs::File::create(path).unwrap();
    let header = |file: &mut std::fs::File| -> std::io::Result<()> {
        file.write_all(b"RIFF")?;
        file.write_all(&(36 + data.len() as u32).to_le_bytes())?;
        file.write_all(b"WAVEfmt ")?;
        file.write_all(&16u32.to_le_bytes())?;
        file.write_all(&1u16.to_le_bytes())?;
        file.write_all(&2u16.to_le_bytes())?;
        file.write_all(&(RATE as u32).to_le_bytes())?;
        file.write_all(&(RATE as u32 * 4).to_le_bytes())?;
        file.write_all(&4u16.to_le_bytes())?;
        file.write_all(&16u16.to_le_bytes())?;
        file.write_all(b"data")?;
        file.write_all(&(data.len() as u32).to_le_bytes())
    };
    header(&mut file).unwrap();
    file.write_all(&data).unwrap();
}

// plays `hits` (seconds, velocity) and renders `seconds`
fn render(params: &LayeredSnareParams, hits: &[(f32, f32)], seconds: f32, bpm: f32) -> (Vec<f32>, Vec<f32>) {
    let mut engine = LayeredSnare::new(RATE);
    let frames = (seconds * RATE) as usize;
    let (mut left, mut right) = (vec![0.0; frames], vec![0.0; frames]);
    let mut position = 0;
    let mut next = 0;
    while position < frames {
        let end = (position + 128).min(frames);
        while next < hits.len() && (hits[next].0 * RATE) as usize <= position {
            engine.note_on(next as u32, hits[next].1, 0.0, params);
            next += 1;
        }
        let (first, second) = (&mut left[position..end], &mut right[position..end]);
        engine.process_stereo(params, bpm, first, second);
        position = end;
    }
    (left, right)
}

fn alone(kind: Kind) -> LayeredSnareParams {
    let mut params = LayeredSnareParams::default();
    params.layers = [Layer::of(kind, 1.0), Layer::of(Kind::Nine, 0.0), Layer::of(Kind::Noise, 0.0)];
    params.punch = 0.0;
    params.clip = 0.0;
    params.room = 0.0;
    params
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "renders".into());
    std::fs::create_dir_all(&dir).unwrap();
    let beat = 0.5;
    let two = [(0.1, 1.0), (0.1 + beat, 0.7)];
    for index in 0..KINDS {
        let kind = Kind::of(index as f32);
        let (left, right) = render(&alone(kind), &two, 1.6, 120.0);
        write(&format!("{dir}/body-{index:02}-{kind:?}.wav"), &left, &right);
        let mut bare = alone(kind);
        bare.layers[0].wires = 0.0;
        bare.layers[0].snap = 0.0;
        let (left, right) = render(&bare, &two, 1.6, 120.0);
        write(&format!("{dir}/bare-{index:02}-{kind:?}.wav"), &left, &right);
    }
    let (left, right) = render(&LayeredSnareParams::default(), &two, 1.6, 120.0);
    write(&format!("{dir}/default.wav"), &left, &right);
    for (index, pre) in [Pre::Reverse, Pre::Riser, Pre::Suck, Pre::Flam, Pre::Ruff].into_iter().enumerate() {
        let length = match pre {Pre::Flam => 30.0, Pre::Ruff => 80.0, _ => 500.0};
        let base = LayeredSnareParams {play: Play::Poly, ..LayeredSnareParams::default()};
        let params = LayeredSnareParams {layers: base.layers.map(|layer| Layer {pre, length, ..layer}), ..base};
        let (left, right) = render(&params, &[(0.0, 1.0)], 1.6, 120.0);
        write(&format!("{dir}/pre-{}-{pre:?}.wav", index + 1), &left, &right);
    }
}
