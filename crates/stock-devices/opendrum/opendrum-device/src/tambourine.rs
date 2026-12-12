use opendrum::tambourine::{Tambourine, TambourineParams};
use crate::{play, Engine, Mapping, Param};

impl Engine for Tambourine {
    type Params = TambourineParams;

    const PARAMS: &'static [Param] = &[
        Param {key: 10, mapping: Mapping::Exponential(0.5, 2.0)},
        Param {key: 11, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 12, mapping: Mapping::Exponential(0.02, 1.5)},
        Param {key: 13, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 14, mapping: Mapping::Linear(0.0, 0.2)},
        Param {key: 15, mapping: Mapping::Exponential(0.01, 2.0)},
        Param {key: 16, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 17, mapping: Mapping::Linear(-36.0, 6.0)},
        Param {key: 18, mapping: Mapping::Linear(0.0, 1.0)},
        Param {key: 19, mapping: Mapping::Index(3)},
        Param {key: 20, mapping: Mapping::Linear(-1.0, 1.0)}
    ];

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
            _ => {}
        }
    }

    crate::forward!(Tambourine, TambourineParams);
}
