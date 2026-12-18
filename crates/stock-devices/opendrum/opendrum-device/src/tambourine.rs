use opendrum::tambourine::{Gesture, Kind, Tambourine, TambourineParams};
use crate::{play, Engine, Mapping, Param};

impl Engine for Tambourine {
    type Params = TambourineParams;

    const PARAMS: &'static [Param] = &[
        Param {key: 10, mapping: Mapping::Exponential(0.25, 2.0)},
        Param {key: 11, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 12, mapping: Mapping::Exponential(0.05, 1.5)},
        Param {key: 13, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 14, mapping: Mapping::Linear(0.0, 0.2)},
        Param {key: 15, mapping: Mapping::Exponential(0.01, 2.0)},
        Param {key: 16, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 17, mapping: Mapping::Linear(-36.0, 6.0)},
        Param {key: 18, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 19, mapping: Mapping::Index(3)},
        Param {key: 21, mapping: Mapping::Index(9)},
        Param {key: 22, mapping: Mapping::Index(5)},
        Param {key: 23, mapping: Mapping::Exponential(2.0, 30.0)},
        Param {key: 24, mapping: Mapping::Linear(0.0, 0.2)},
        Param {key: 25, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 26, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 27, mapping: Mapping::Exponential(0.5, 2.0)},
        Param {key: 28, mapping: Mapping::Linear(-1.0, 1.0)},
        Param {key: 29, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 30, mapping: Mapping::Linear(0.0, 1.0)}
    ];

    // no Pan, the track pans and Width spreads the jingles
    const PANNING: usize = usize::MAX;

    fn set(params: &mut TambourineParams, index: usize, value: f32) {
        match index {
            0 => params.tune = value,
            1 => params.density = value,
            2 => params.ring = value,
            3 => params.bright = value,
            4 => params.swell = value,
            5 => params.shake = value,
            6 => params.head = value,
            7 => params.volume = value,
            8 => params.velocity = value,
            9 => params.play = play(value),
            10 => params.kind = Kind::of(value),
            11 => params.gesture = Gesture::of(value),
            12 => params.rate = value,
            13 => params.spread = value,
            14 => params.click = value,
            15 => params.strike = value,
            16 => params.head_tune = value,
            17 => params.curve = value,
            18 => params.width = value,
            19 => params.frame = value,
            _ => {}
        }
    }

    fn process_stereo(&mut self, params: &TambourineParams, _bpm: f32, left: &mut [f32], right: &mut [f32]) {
        Tambourine::process_stereo(self, params, left, right)
    }

    crate::forward!(Tambourine, TambourineParams);
}
