use serde_json::json;

use super::fixture_receipt::fixture_receipt;
use super::receipt_mirror::ReceiptMirror;
use super::{DurationWord, Durations, FailingTest, Reach};

#[test]
fn its_optional_parts_are_left_out_when_empty_and_written_when_set() {
    let mirror = || -> ReceiptMirror { serde_json::from_value(serde_json::to_value(fixture_receipt()).unwrap()).unwrap() };
    let blank = serde_json::to_value(mirror()).unwrap();
    for key in ["flaky", "reach", "only", "durations", "build", "signature"] {
        assert!(blank.get(key).is_none(), "{key} left out: {blank}");
    }
    let mut set = mirror();
    set.flaky = vec![FailingTest { name: "t::f".into(), place: "src/a.rs:7".into(), message: "first".into() }];
    set.reach = Some(Reach {
        base: "c0de".into(),
        tests: vec!["tests/a.rs".into()],
        base_receipt: json!({}),
        completeness: Vec::new(),
    });
    set.only = Some(vec!["t::a".into()]);
    set.durations = Some(Durations { wall: DurationWord::Measured, cpu: DurationWord::Pending, build: DurationWord::NotApplicable });
    set.build = Some("b1".into());
    set.signature = Some("s1".into());
    let value = serde_json::to_value(set).unwrap();
    let rows = [
        ("flaky", json!([{"name": "t::f", "place": "src/a.rs:7", "message": "first"}])),
        ("reach", json!({"base": "c0de", "tests": ["tests/a.rs"], "base_receipt": {}})),
        ("only", json!(["t::a"])),
        ("durations", json!({"wall": "measured", "cpu": "pending", "build": "not_applicable"})),
        ("build", json!("b1")),
        ("signature", json!("s1")),
    ];
    for (key, expected) in rows {
        assert_eq!(value[key], expected, "{key}");
    }
}
