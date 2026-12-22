//! The schema's fields and defaults agree with the engine's parameters.

use opendrum::layered_snare::{LayeredSnare, LayeredSnareParams};
use opendrum_device::Engine;

fn schema() -> serde_json::Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../schema.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn every_parameter_has_a_field_and_its_default() {
    let schema = schema();
    let fields = schema[0]["class"]["fields"].as_object().unwrap();
    let defaults = format!("{:?}", LayeredSnareParams::default());
    for (index, param) in LayeredSnare::PARAMS.iter().enumerate() {
        let field = &fields[&param.key.to_string()];
        let value = match &field["value"] {
            serde_json::Value::Bool(on) => if *on {1.0} else {0.0},
            number => number.as_f64().unwrap() as f32
        };
        let mut params = LayeredSnareParams::default();
        LayeredSnare::set(&mut params, index, value);
        assert_eq!(format!("{params:?}"), defaults, "field {} ({}) default {value}", param.key, field["name"]);
    }
    let parameters = fields.values().filter(|field| field.get("parameter").is_some()).count();
    assert_eq!(parameters, LayeredSnare::PARAMS.len());
}
