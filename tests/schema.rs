//! The schema agrees with the DSP's parameters and mappings.

use math::value_mapping::ValueMapping;
use polinom_weite::{BYPASS_MAPPING, WIDTH_MAPPING};

fn fields() -> serde_json::Map<String, serde_json::Value> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/schema.json");
    let schema: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    schema[0]["class"]["fields"].as_object().unwrap().clone()
}

#[test]
fn the_ranges_match_the_mappings() {
    let fields = fields();
    let width = &fields["10"]["constraints"];
    assert_eq!((width["min"].as_f64().unwrap() as f32, width["max"].as_f64().unwrap() as f32), (WIDTH_MAPPING.y(0.0), WIDTH_MAPPING.y(1.0)));
    let bypass = &fields["11"]["constraints"];
    assert_eq!((bypass["min"].as_f64().unwrap() as f32, bypass["max"].as_f64().unwrap() as f32), (BYPASS_MAPPING.y(0.0), BYPASS_MAPPING.y(1.0)));
    assert_eq!(fields["10"]["name"], "width");
    assert_eq!(fields["11"]["name"], "lowBypass");
    assert_eq!(fields["12"]["name"], "mono");
}
