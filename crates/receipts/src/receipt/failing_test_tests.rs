use serde_json::json;

use super::FailingTest;

#[test]
fn its_json_keys_are_the_contract_names() {
    let failing = FailingTest { name: "t::x".into(), place: "src/a.rs:3".into(), message: "boom".into() };
    assert_eq!(
        serde_json::to_value(&failing).unwrap(),
        json!({"name": "t::x", "place": "src/a.rs:3", "message": "boom"})
    );
}
