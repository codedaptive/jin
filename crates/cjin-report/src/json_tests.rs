// codechi:test zut
use super::{Answer, CheckDeadline, LateFault, NotKept, NotKeptReason, Ran, Report};
use cjin_cases::{TestCase, TestKind, ToolFault};
use serde_json::{json, Value};
use std::time::Instant;

#[test]
fn json_names_set_aside_or_null() {
    let default: Value = serde_json::from_str(&Report::default().json()).unwrap();
    assert_eq!(default.get("set_aside"), Some(&Value::Null));
    let report = Report {
        set_aside: Some(("/r/.cjin/store.db".into(), "/r/.cjin/store-2.db".into())),
        ..Report::default()
    };
    let output: Value = serde_json::from_str(&report.json()).unwrap();
    assert_eq!(output.get("set_aside"), Some(&json!({"old": "/r/.cjin/store.db", "new": "/r/.cjin/store-2.db"})));
}

#[test]
fn json_cuts_reasons_and_carries_run_error() {
    let diagnosis = (1..=60).map(|n| format!("e{n}")).collect::<Vec<_>>().join("\n");
    let bounded = concat!(
        "10 earlier lines (31 bytes) not shown\n",
        "e11\ne12\ne13\ne14\ne15\ne16\ne17\ne18\ne19\ne20\n",
        "e21\ne22\ne23\ne24\ne25\ne26\ne27\ne28\ne29\ne30\n",
        "e31\ne32\ne33\ne34\ne35\ne36\ne37\ne38\ne39\ne40\n",
        "e41\ne42\ne43\ne44\ne45\ne46\ne47\ne48\ne49\ne50\n",
        "e51\ne52\ne53\ne54\ne55\ne56\ne57\ne58\ne59\ne60"
    );
    let reasons: Vec<String> = (1..=12).map(|n| format!("r{n}")).collect();
    let ten = json!(["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10"]);
    let twelve = json!(["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10", "and 2 more"]);
    let with_error = json!([bounded, "r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10", "and 2 more"]);
    let mut failures = Vec::new();
    let picked = vec!["picked".to_string()];
    for (name, pending, outcome, why_error, why, expected) in [
        ("ran ten", false, "pass", "", &reasons[..10], ten.clone()),
        ("ran twelve", false, "pass", "", &reasons[..], twelve.clone()),
        ("pending ten", true, "", "", &reasons[..10], ten),
        ("pending twelve", true, "", "", &reasons[..], twelve.clone()),
        ("error", false, "error", diagnosis.as_str(), &reasons[..], with_error.clone()),
        ("fail", false, "fail", diagnosis.as_str(), &reasons[..], with_error.clone()),
        ("pass includes error", false, "pass", diagnosis.as_str(), &reasons[..], with_error),
        ("empty error", false, "error", "", &reasons[..], twelve.clone()),
        ("whitespace error", false, "error", "  \n ", &reasons[..], twelve),
        ("pass diagnosis", false, "pass", "note", &[][..], json!(["note"])),
        ("blank diagnosis", false, "pass", " \t\n ", &[][..], json!([])),
        ("error diagnosis and reason", false, "error", "boom", &picked[..], json!(["boom", "picked"])),
        ("fail diagnosis and reason", false, "fail", "boom", &picked[..], json!(["boom", "picked"])),
        ("skipped", false, "skipped", diagnosis.as_str(), &reasons[..], json!([])),
    ] {
        let case = TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
        let mut report = Report::default();
        if pending {
            report.pending.push((case, why.to_vec()));
        } else {
            report.ran.push(Ran {
                case, outcome: outcome.into(), why_error: why_error.into(), seconds: Some(0.0),
                result_id: String::new(), output: String::new(), rows: vec![], reads: vec![],
                compiled: Default::default(), why: why.to_vec(), duration_ms: Some(0), file_duration_ms: None, reason: None,
            });
        }
        let output: Value = serde_json::from_str(&report.json()).unwrap();
        let actual = &output["tests"][0]["why"];
        if actual != &expected {
            failures.push(format!("{name}: got {actual}, expected {expected}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn json_reports_measured_and_unmeasured_seconds() {
    let case = |id: &str| TestCase {
        id: id.into(), runner: "cargo".into(),
        kind: TestKind::Cargo { root: "pkg".into(), kind: "test".into(), target: "group".into(), name: id.into() },
    };
    let mut report = Report::default();
    for (id, seconds, duration_ms, file_duration_ms) in [
        ("grouped", None, None, Some(12_000)),
        ("measured", Some(5.001), Some(5001), None),
        ("zero", Some(0.0), Some(0), None),
    ] {
        report.ran.push(Ran {
            case: case(id), outcome: "pass".into(), why_error: String::new(), reason: None,
            seconds, duration_ms, file_duration_ms, result_id: String::new(), output: String::new(),
            rows: vec![], reads: vec![], compiled: Default::default(), why: vec![],
        });
    }
    report.pending.push((case("pending"), vec![]));
    let output: Value = serde_json::from_str(&report.json()).unwrap();
    let rows = output["tests"].as_array().unwrap();
    let mut failures = Vec::new();
    for (id, expected) in [
        ("grouped", Value::Null), ("measured", json!(5.001)), ("zero", json!(0.0)), ("pending", Value::Null),
    ] {
        let actual = rows.iter().find(|row| row["test"] == id).and_then(|row| row.get("seconds"));
        if actual != Some(&expected) {
            failures.push(format!("{id}: expected seconds {expected}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn first_fault_paths() {
    let mut uncovered = ToolFault::new("no-runner", "add roots");
    uncovered.paths = vec!["a/x.rs".into(), "b/y.rs".into()];
    assert_eq!(uncovered.line(), "tool fault: no-runner; slower path: add roots");
    for (fault, expected) in [
        (uncovered, json!({"reason": "no-runner", "slower_path": "add roots", "paths": ["a/x.rs", "b/y.rs"]})),
        (ToolFault::internal(), json!({"reason": "internal", "slower_path": "the tests run by their own tool, without Jin"})),
    ] {
        let report = Report { exit: 4, faults: vec![fault, ToolFault::new("git", "run git")], ..Report::default() };
        let output: Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(output["fault"], expected);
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
                outcome: "pass".into(), result_id: id.into(), message: String::new(), reason: None,
            })],
            ran: vec![Ran {
                case: case("fresh"), outcome: "pass".into(), result_id: id.into(),
                why_error: String::new(), reason: None, seconds: Some(0.0), output: String::new(),
                rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: Some(0), file_duration_ms: None,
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
        ("skipped", Some(cjin_rows::Reason::Reported), Value::Null),
        ("skipped", None, Value::Null),
    ] {
        let report = Report {
            ran: vec![Ran {
                case: case.clone(), outcome: outcome.into(), result_id: "1".into(),
                why_error: String::new(), reason: reason.clone(), seconds: Some(0.0), output: String::new(),
                rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: Some(0), file_duration_ms: None,
            }],
            ..Report::default()
        };
        let output: Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(output["tests"][0].get("reason"), Some(&expected), "{outcome} {reason:?}");
    }
}

#[test]
fn answered_rows_carry_their_reason_word_or_null() {
    for (reason, expected) in [
        (Some(cjin_rows::Reason::Exit(3)), json!("exit 3")),
        (None, Value::Null),
    ] {
        let case = TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
        let report = Report {
            answered: vec![(case, Answer {
                outcome: "fail".into(), result_id: "r".into(), message: String::new(), reason: reason.clone(),
            })],
            ..Report::default()
        };
        let output: Value = serde_json::from_str(&report.json()).unwrap();
        let row = &output["tests"][0];
        assert!(row.as_object().unwrap().contains_key("reason"), "{reason:?}");
        assert_eq!(row["reason"], expected, "{reason:?}");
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
                why_error: String::new(), reason: None, seconds: Some(0.0), rows: vec![], reads: vec![],
                compiled: Default::default(), why: vec![], duration_ms: Some(0), file_duration_ms: None,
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

#[test]
fn each_exit_has_one_home_for_its_ending() {
    let stop = "Jin was told to stop; it ended 0 runs and launched nothing more.";
    let git = "tool fault: git; slower path: run git";
    let build = "tool fault: build; slower path: run build";
    let git_json = json!({"reason": "git", "slower_path": "run git"});
    for (row, exit, stop_line, early, late, fault, findings, ending, work_stopped, said) in [
        ("exit 4", 4, Some(stop), vec!["git"], None, git_json.clone(), json!(["earlier", stop]), Value::Null, Value::Null,
            vec!["finding: earlier", stop, git]),
        ("exit 4, two faults", 4, Some(stop), vec!["git", "build"], None, git_json, json!(["earlier", stop, build]), Value::Null, Value::Null,
            vec!["finding: earlier", stop, build, git]),
        ("exit 5, late fault", 5, Some(stop), vec![], Some("git"), Value::Null, json!(["earlier", git]), Value::Null, json!(stop),
            vec!["finding: earlier", git, stop]),
        ("exit 1, two faults", 1, Some(stop), vec!["git", "build"], None, Value::Null, json!(["earlier", git, build]), json!(stop), Value::Null,
            vec!["finding: earlier", git, build, stop]),
        ("exit 0, late fault", 0, None, vec![], Some("git"), Value::Null, json!(["earlier", git]), Value::Null, Value::Null,
            vec!["finding: earlier", git]),
    ] {
        let mut report = Report { exit, stop_line: stop_line.map(String::from), findings: vec!["earlier".into()], ..Report::default() };
        for reason in early {
            report.add_fault(ToolFault::new(reason, format!("run {reason}")));
        }
        if let Some(reason) = late {
            report.add_late_fault(LateFault { fault: ToolFault::new(reason, format!("run {reason}")), met: Instant::now() });
        }
        let output: Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(output["fault"], fault, "{row}");
        assert_eq!(output["findings"], findings, "{row}");
        assert_eq!(output["stop_line"], ending, "{row}");
        assert_eq!(output["work_stopped"], work_stopped, "{row}");
        let text = report.text();
        let lines: Vec<&str> = text.lines().filter(|line| !line.starts_with("0 tests: ")).collect();
        assert_eq!(lines, said, "{row}: {text}");
    }
}
