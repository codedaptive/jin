use serde_json::{json, Value};

use super::tests_text::TestsText;
use super::TestsPart;

fn text(extra: Value) -> TestsText {
    let mut value = json!({"failures": [], "list": "0011", "earlier_list": null, "missing": ["t::gone"]});
    value.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    serde_json::from_value(value).unwrap()
}

fn part(passed: u64, failed: u64, skipped: u64) -> TestsPart {
    TestsPart {
        passed,
        failed,
        skipped,
        failures: vec![],
        list: "0011".into(),
        earlier_list: None,
        missing: vec!["t::gone".into()],
    }
}

#[test]
fn into_part_reads_counts_exactly_when_the_tests_are_counted() {
    let refused = |message: &str| Err(message.to_owned());
    let there = |key: &str| refused(&format!("tests.{key} is there and tests.not_counted is true"));
    let missing = |key: &str| refused(&format!("tests.{key} is missing and tests are counted"));
    let rows = [
        ("not counted, no counts", json!({"not_counted": true}), Ok(part(0, 0, 0))),
        ("not counted, passed", json!({"not_counted": true, "passed": 0}), there("passed")),
        ("not counted, failed", json!({"not_counted": true, "failed": 1}), there("failed")),
        ("not counted, skipped", json!({"not_counted": true, "skipped": 2}), there("skipped")),
        ("not counted, passed null", json!({"not_counted": true, "passed": null}), there("passed")),
        ("null flag", json!({"not_counted": null, "passed": 3, "failed": 1, "skipped": 2}), refused("tests.not_counted is null")),
        ("counted, no passed", json!({"failed": 1, "skipped": 2}), missing("passed")),
        ("counted, no failed", json!({"passed": 3, "skipped": 2}), missing("failed")),
        ("counted, no skipped", json!({"passed": 3, "failed": 1}), missing("skipped")),
        ("counted, passed null", json!({"passed": null, "failed": 1, "skipped": 2}), refused("tests.passed is null and tests are counted")),
        ("false, no counts", json!({"not_counted": false}), missing("passed")),
        ("counted, all counts", json!({"passed": 3, "failed": 1, "skipped": 2}), Ok(part(3, 1, 2))),
        ("false, all counts", json!({"not_counted": false, "passed": 3, "failed": 1, "skipped": 2}), Ok(part(3, 1, 2))),
    ];
    for (case, extra, expected) in rows {
        assert_eq!(text(extra).into_part(), expected, "{case}");
    }
}
