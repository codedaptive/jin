use serde_json::json;

use super::TestsPart;

#[test]
fn its_json_keys_are_the_contract_names() {
    let part = TestsPart {
        passed: 3,
        failed: 0,
        skipped: 1,
        failures: Vec::new(),
        list: "0011".into(),
        earlier_list: Some("2233".into()),
        missing: vec!["t::gone".into()],
    };
    assert_eq!(
        serde_json::to_value(&part).unwrap(),
        json!({
            "passed": 3, "failed": 0, "skipped": 1, "failures": [], "list": "0011",
            "earlier_list": "2233", "missing": ["t::gone"]
        })
    );
}
