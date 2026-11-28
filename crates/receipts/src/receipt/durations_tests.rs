use serde_json::json;

use super::{DurationWord, Durations};

#[test]
fn its_json_keys_are_the_contract_names() {
    let words = Durations { wall: DurationWord::Measured, cpu: DurationWord::Pending, build: DurationWord::NotApplicable };
    let value = serde_json::to_value(&words).unwrap();
    assert_eq!(value, json!({"wall": "measured", "cpu": "pending", "build": "not_applicable"}));
    assert_eq!(serde_json::from_value::<Durations>(value).unwrap(), words);
}
