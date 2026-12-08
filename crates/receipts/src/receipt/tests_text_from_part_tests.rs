use serde_json::json;

use super::tests_text::TestsText;
use super::TestsPart;

#[test]
fn from_a_part_writes_every_count_and_no_not_counted() {
    let part = TestsPart {
        passed: 3,
        failed: 1,
        skipped: 2,
        failures: vec![],
        list: "0011".into(),
        earlier_list: None,
        missing: vec!["t::gone".into()],
    };
    let expected = json!({
        "passed": 3, "failed": 1, "skipped": 2, "failures": [], "list": "0011", "earlier_list": null, "missing": ["t::gone"]
    });
    assert_eq!(serde_json::to_value(TestsText::from(part)).unwrap(), expected);
}
