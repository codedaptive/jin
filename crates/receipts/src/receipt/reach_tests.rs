use serde_json::json;

use super::Reach;

#[test]
fn its_json_has_the_contract_keys_and_reads_back_whole() {
    let text = json!({
        "base": "a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0",
        "tests": ["tests/a.rs", "tests/b.rs"],
        "base_receipt": {"id": "6eaa04fe3e6e095c", "time": {"wall_seconds": 1.25}},
    });
    let reach = Reach {
        base: "a1b2c3d4e5f6a7b8c9d0a1b2c3d4e5f6a7b8c9d0".into(),
        tests: vec!["tests/a.rs".into(), "tests/b.rs".into()],
        base_receipt: json!({"id": "6eaa04fe3e6e095c", "time": {"wall_seconds": 1.25}}),
    };
    assert_eq!(serde_json::to_value(&reach).unwrap(), text);
    assert_eq!(serde_json::from_value::<Reach>(text).unwrap(), reach);
}
