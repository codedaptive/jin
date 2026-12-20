use super::{Answer, CheckDeadline, Ran, Report, TestCase};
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
                why_error: String::new(), reason: None, seconds: 0.0, output: String::new(),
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

#[test]
fn ran_rows_carry_their_reason_word_or_null() {
    let case = TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
    for (outcome, reason, expected) in [
        ("error", Some(cjin_rows::Reason::Signal("SIGKILL".into())), json!("signal SIGKILL")),
        ("error", Some(cjin_rows::Reason::Exit(3)), json!("exit 3")),
        ("pass", Some(cjin_rows::Reason::Reported), json!("reported")),
        ("error", None, Value::Null),
        ("skipped", Some(cjin_rows::Reason::Reported), json!("reported")),
        ("skipped", None, Value::Null),
    ] {
        let report = Report {
            ran: vec![Ran {
                case: case.clone(), outcome: outcome.into(), result_id: "1".into(),
                why_error: String::new(), reason: reason.clone(), seconds: 0.0, output: String::new(),
                rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: 0,
            }],
            ..Report::default()
        };
        let output: Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(output["tests"][0].get("reason"), Some(&expected), "{outcome} {reason:?}");
    }
}

#[test]
fn check_deadline_is_structured_in_json_and_said_once_in_text() {
    for (name, deadline, expected) in [
        ("not fired", None, Value::Null),
        ("fired", Some(CheckDeadline {
            rows_to_check: 917, rows_checked: 631, node: "zone:search".into(), level: "zit".into(), seconds_in: 61.25,
        }), json!({"rows_to_check": 917, "rows_checked": 631, "node": "zone:search", "level": "zit", "seconds_in": 61.25})),
    ] {
        let report = Report { check_deadline: deadline, ..Report::default() };
        let output: Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(output.get("check_deadline"), Some(&expected), "{name}");
        assert_eq!(output["fault"], Value::Null, "{name}");
        assert_eq!(output["refusal"], Value::Null, "{name}");
        assert_eq!(output["findings"], json!([]), "{name}");
        assert_eq!(output["exit"], 0, "{name}");
        assert_eq!(crate::finish::exit_code(&report), 0, "{name}");
        if name == "fired" {
            let text = report.text();
            assert!(report.check_deadline.as_ref().unwrap().line().contains("631 of 917 checked"), "{name}: {text}");
            let lines: Vec<_> = text.lines().filter(|line| line.contains("917") && line.contains("631")
                && line.contains("zone:search") && line.contains("zit")).collect();
            assert_eq!(lines.len(), 1, "{name}: {text}");
        }
    }
}
