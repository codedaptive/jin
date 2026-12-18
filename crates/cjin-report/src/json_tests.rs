use super::{Answer, Ran, Report, TestCase};
use cjin_cases::TestKind;
use serde_json::{json, Value};

#[test]
fn reports_only_stored_result_ids() {
    let case = |node: &str| TestCase {
        id: format!("py:{node}"),
        runner: "py".into(),
        kind: TestKind::Pytest { node: node.into() },
    };
    for (id, expected) in [("", Value::Null), ("abc123", json!("abc123"))] {
        let report = Report {
            answered: vec![(case("cached"), Answer {
                outcome: "pass".into(), result_id: id.into(), message: String::new(),
            })],
            ran: vec![Ran {
                case: case("fresh"), outcome: "pass".into(), result_id: id.into(),
                why_error: String::new(), seconds: 0.0, output: String::new(),
                rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: 0,
            }],
            ..Report::default()
        };
        let text = report.text();
        assert!(text.contains("py:cached"));
        assert!(text.contains("py:fresh"));
        if id.is_empty() {
            assert!(!text.contains("(result"));
        } else {
            assert!(text.contains("(result abc123)"));
        }
        let output: Value = serde_json::from_str(&report.json()).unwrap();
        for test in ["py:cached", "py:fresh"] {
            let row = output["tests"].as_array().unwrap().iter().find(|r| r["test"] == test).unwrap();
            assert_eq!(row["result_id"], expected, "{test} with id {id:?}");
        }
    }
}
