use serde_json::json;

use super::fixture_receipt::fixture_receipt;
use super::{receipt_value, FailingTest};

#[test]
fn the_value_keeps_its_keys_sorted() {
    let mut with_flaky = fixture_receipt();
    with_flaky.flaky = vec![FailingTest {
        name: "t::flaky".into(), place: "src/a.rs:7".into(), message: "first failure".into(),
    }];
    let rows = [
        ("empty", fixture_receipt(),
            vec!["check", "code", "id", "log", "machine", "outcome", "platform", "selection", "tests", "time", "tools"], None),
        ("flaky", with_flaky,
            vec!["check", "code", "flaky", "id", "log", "machine", "outcome", "platform", "selection", "tests", "time", "tools"],
            Some(json!([{"message": "first failure", "name": "t::flaky", "place": "src/a.rs:7"}]))),
    ];
    for (name, receipt, expected_keys, expected_flaky) in rows {
        let value = receipt_value(&receipt);
        let keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, expected_keys, "{name}");
        assert_eq!(value.get("flaky"), expected_flaky.as_ref(), "{name}");
    }
}
