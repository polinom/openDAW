use opendrum::tambourine::{Gesture, Kind, Tambourine, TambourineParams};
use crate::{play, Engine, Mapping, Param};

impl Engine for Tambourine {
    type Params = TambourineParams;

    const PARAMS: &'static [Param] = &[
        Param {key: 10, mapping: Mapping::Exponential(0.0625, 4.0)},
        Param {key: 11, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 12, mapping: Mapping::Exponential(0.05, 1.5)},
        Param {key: 13, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 14, mapping: Mapping::Linear(0.0, 0.2)},
        Param {key: 15, mapping: Mapping::Exponential(0.01, 2.0)},
        Param {key: 16, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 17, mapping: Mapping::Linear(-36.0, 6.0)},
        Param {key: 18, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 19, mapping: Mapping::Index(3)},
        Param {key: 21, mapping: Mapping::Index(11)},
        Param {key: 22, mapping: Mapping::Index(5)},
        Param {key: 23, mapping: Mapping::Exponential(2.0, 30.0)},
        Param {key: 24, mapping: Mapping::Linear(0.0, 0.2)},
        Param {key: 25, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 26, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 27, mapping: Mapping::Exponential(0.25, 8.0)},
        Param {key: 28, mapping: Mapping::Linear(-1.0, 1.0)},
        Param {key: 29, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 30, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 31, mapping: Mapping::Index(11)},
        Param {key: 32, mapping: Mapping::Index(11)},
        Param {key: 33, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 34, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 35, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 36, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 37, mapping: Mapping::Exponential(0.0625, 4.0)},
        Param {key: 38, mapping: Mapping::Exponential(0.05, 1.5)},
        Param {key: 39, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 40, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 41, mapping: Mapping::Linear(0.0, 0.2)},
        Param {key: 42, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 43, mapping: Mapping::Exponential(0.0625, 4.0)},
        Param {key: 44, mapping: Mapping::Exponential(0.05, 1.5)},
        Param {key: 45, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 46, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 47, mapping: Mapping::Linear(0.0, 0.2)},
        Param {key: 48, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 49, mapping: Mapping::Index(5)},
        Param {key: 50, mapping: Mapping::Exponential(2.0, 30.0)},
        Param {key: 51, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 52, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 53, mapping: Mapping::Linear(0.0, 0.2)},
        Param {key: 54, mapping: Mapping::Exponential(0.01, 2.0)},
        Param {key: 55, mapping: Mapping::Linear(-1.0, 1.0)},
        Param {key: 56, mapping: Mapping::Index(5)},
        Param {key: 57, mapping: Mapping::Exponential(2.0, 30.0)},
        Param {key: 58, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 59, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 60, mapping: Mapping::Linear(0.0, 0.2)},
        Param {key: 61, mapping: Mapping::Exponential(0.01, 2.0)},
        Param {key: 62, mapping: Mapping::Linear(-1.0, 1.0)},
        Param {key: 63, mapping: Mapping::Toggle},
        Param {key: 64, mapping: Mapping::Toggle},
        Param {key: 65, mapping: Mapping::Toggle},
        Param {key: 66, mapping: Mapping::Toggle},
        Param {key: 67, mapping: Mapping::Toggle},
        Param {key: 68, mapping: Mapping::Toggle},
        Param {key: 69, mapping: Mapping::Linear(-1.0, 1.0)},
        Param {key: 70, mapping: Mapping::Linear(-1.0, 1.0)},
        Param {key: 71, mapping: Mapping::Linear(-1.0, 1.0)}
    ];

    // no device Pan, the track pans, every layer has its own and Width spreads the jingles
    const PANNING: usize = usize::MAX;

    fn set(params: &mut TambourineParams, index: usize, value: f32) {
        let layers = &mut params.layers;
        match index {
            0 => layers[0].tune = value,
            1 => layers[0].density = value,
            2 => layers[0].ring = value,
            3 => layers[0].bright = value,
            4 => layers[0].swell = value,
            5 => layers[0].shake = value,
            6 => params.head = value,
            7 => params.volume = value,
            8 => params.velocity = value,
            9 => params.play = play(value),
            10 => layers[0].kind = Kind::of(value),
            11 => layers[0].gesture = Gesture::of(value),
            12 => layers[0].rate = value,
            13 => layers[0].spread = value,
            14 => layers[0].click = value,
            15 => layers[0].strike = value,
            16 => params.head_tune = value,
            17 => layers[0].curve = value,
            18 => params.width = value,
            19 => params.frame = value,
            20 => layers[1].kind = Kind::of(value),
            21 => layers[2].kind = Kind::of(value),
            22 => layers[0].metal = value,
            23..=25 => layers[index - 23].level = value,
            26..=37 => {
                let layer = &mut layers[1 + (index - 26) / 6];
                match (index - 26) % 6 {
                    0 => layer.tune = value,
                    1 => layer.ring = value,
                    2 => layer.bright = value,
                    3 => layer.metal = value,
                    4 => layer.spread = value,
                    _ => layer.click = value
                }
            }
            38..=51 => {
                let layer = &mut layers[1 + (index - 38) / 7];
                match (index - 38) % 7 {
                    0 => layer.gesture = Gesture::of(value),
                    1 => layer.rate = value,
                    2 => layer.density = value,
                    3 => layer.strike = value,
                    4 => layer.swell = value,
                    5 => layer.shake = value,
                    _ => layer.curve = value
                }
            }
            52..=54 => layers[index - 52].mute = value >= 0.5,
            55..=57 => layers[index - 55].solo = value >= 0.5,
            58..=60 => layers[index - 58].pan = value,
            _ => {}
        }
    }

    fn process_stereo(&mut self, params: &TambourineParams, _bpm: f32, left: &mut [f32], right: &mut [f32]) {
        Tambourine::process_stereo(self, params, left, right)
    }

    crate::forward!(Tambourine, TambourineParams);
}
