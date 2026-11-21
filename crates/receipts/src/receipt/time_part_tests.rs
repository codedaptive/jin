use serde_json::json;

use super::TimePart;

#[test]
fn its_json_keys_are_the_contract_names() {
    let part = TimePart { started_ms: 7, wall_seconds: 1.5, cpu_seconds: 0.25, build_seconds: Some(0.5), load: None };
    assert_eq!(
        serde_json::to_value(&part).unwrap(),
        json!({"started_ms": 7, "wall_seconds": 1.5, "cpu_seconds": 0.25, "build_seconds": 0.5, "load": null})
    );
}
