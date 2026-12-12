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
        completeness: Vec::new(),
    };
    assert_eq!(serde_json::to_value(&reach).unwrap(), text);
    assert_eq!(serde_json::from_value::<Reach>(text).unwrap(), reach);
}

#[test]
fn completeness_round_trips_without_changing_legacy_bytes() {
    for (text, reasons) in [
        (r#"{"base":"abc","tests":[],"base_receipt":{}}"#, vec![]),
        (r#"{"base":"abc","tests":[],"base_receipt":{},"completeness":["partial","stale"]}"#, vec!["partial", "stale"]),
    ] {
        let reach: Reach = serde_json::from_str(text).unwrap();
        assert_eq!(reach.completeness, reasons);
        assert_eq!(serde_json::to_string(&reach).unwrap(), text);
    }
}
