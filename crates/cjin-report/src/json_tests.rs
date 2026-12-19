// codechi:test zut
use super::{Answer, CheckDeadline, NotKept, NotKeptReason, Ran, Report, TestCase};
use cjin_cases::{TestKind, ToolFault};
use serde_json::{json, Value};

#[test]
fn first_fault_paths() {
    let mut uncovered = ToolFault::new("no-runner", "add roots");
    uncovered.paths = vec!["a/x.rs".into(), "b/y.rs".into()];
    assert_eq!(uncovered.line(), "tool fault: no-runner; slower path: add roots");
    for (fault, expected) in [
        (uncovered, json!({"reason": "no-runner", "slower_path": "add roots", "paths": ["a/x.rs", "b/y.rs"]})),
        (ToolFault::internal(), json!({"reason": "internal", "slower_path": "the tests run by their own tool, without Jin"})),
    ] {
        let report = Report { faults: vec![fault, ToolFault::new("git", "run git")], ..Report::default() };
        let output: Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(output["fault"], expected);
        assert_eq!(output["faults"], json!([expected, {"reason": "git", "slower_path": "run git"}]));
    }
}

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

#[test]
fn json_reports_why_a_run_was_not_kept() {
    for (name, pending, result_id, not_kept, expected_not_kept, expected_id, expected_outcome) in [
        (
            "untracked", false, "",
            Some(NotKept { reason: NotKeptReason::Untracked, path: "crates/a/fixture.txt".into() }),
            Some(json!({"reason": "untracked", "path": "crates/a/fixture.txt"})), Value::Null, json!("pass"),
        ),
        (
            "changed", true, "",
            Some(NotKept { reason: NotKeptReason::Changed, path: "src/lib.rs".into() }),
            Some(json!({"reason": "changed", "path": "src/lib.rs"})), Value::Null, json!("unproven"),
        ),
        ("kept", false, "abc123", None, None, json!("abc123"), json!("pass")),
    ] {
        let case = TestCase { id: "py:fresh".into(), runner: "py".into(), kind: TestKind::Pytest { node: "fresh".into() } };
        let mut report = Report::default();
        if let Some(not_kept) = not_kept {
            report.not_kept.insert(case.id.clone(), not_kept);
        }
        if pending {
            report.pending.push((case, vec!["src/lib.rs".into()]));
        } else {
            report.ran.push(Ran {
                case, outcome: "pass".into(), result_id: result_id.into(), output: String::new(),
                why_error: String::new(), seconds: 0.0, rows: vec![], reads: vec![],
                compiled: Default::default(), why: vec![], duration_ms: 0,
            });
        }
        let json: Value = serde_json::from_str(&report.json()).unwrap();
        let row = json["tests"].as_array().unwrap().iter().find(|row| row["test"] == "py:fresh").unwrap();
        assert_eq!(row.get("not_kept"), expected_not_kept.as_ref(), "{name}");
        assert_eq!(row["result_id"], expected_id, "{name}");
        assert_eq!(row["outcome"], expected_outcome, "{name}");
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
