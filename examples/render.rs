//! Renders raw interleaved stereo f32 through Weite: render <in.f32> <out.f32> <sample rate> <width %> <bypass Hz> [mono]

use std::io::{Read, Write};
use polinom_weite::widener::Widener;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut bytes = Vec::new();
    std::fs::File::open(&args[1]).unwrap().read_to_end(&mut bytes).unwrap();
    let samples: Vec<f32> = bytes.chunks_exact(4).map(|chunk| f32::from_le_bytes(chunk.try_into().unwrap())).collect();
    let frames = samples.len() / 2;
    let left: Vec<f32> = (0..frames).map(|index| samples[index * 2]).collect();
    let right: Vec<f32> = (0..frames).map(|index| samples[index * 2 + 1]).collect();
    let sample_rate: f32 = args[3].parse().unwrap();
    let mut widener: Box<Widener> = unsafe { Box::new(std::mem::zeroed()) };
    widener.init(sample_rate);
    widener.set_width(args[4].parse::<f32>().unwrap() * 0.01);
    widener.set_bypass(args[5].parse().unwrap());
    widener.set_mono(args.get(6).is_some_and(|value| value == "mono"));
    let (mut out_left, mut out_right) = (vec![0.0f32; frames], vec![0.0f32; frames]);
    for start in (0..frames).step_by(128) {
        widener.process(&left, &right, &mut out_left, &mut out_right, start, (start + 128).min(frames));
    }
    let mut output = std::fs::File::create(&args[2]).unwrap();
    let bytes: Vec<u8> = (0..frames).flat_map(|index| [out_left[index], out_right[index]]).flat_map(f32::to_le_bytes).collect();
    output.write_all(&bytes).unwrap();
}
