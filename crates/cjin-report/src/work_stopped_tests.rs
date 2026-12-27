// codechi:test zut
use crate::Report;
use cjin_cases::ToolFault;
use serde_json::{json, Value};

#[test]
fn each_exit_5_cause_ends_in_work_stopped() {
    let run_line = "a/data changed while py:t ran. Prove again when nothing is editing the tree.";
    let receipt_line = "zone:a zut: the store refused its receipt: py:t no longer holds.";
    let rows = [
        (
            "bound",
            Report {
                exit: 5,
                stop_line: Some("the bound passed; tests left: py:t (1). Repeat the same command.".into()),
                ..Report::default()
            },
            Some("the bound passed; tests left: py:t (1). Repeat the same command."),
            Value::Null,
            json!([]),
        ),
        (
            "told",
            Report {
                exit: 5,
                told: true,
                stop_line: Some("Jin was told to stop; it ended 1 run and launched nothing more. Repeat the same command.".into()),
                ..Report::default()
            },
            Some("Jin was told to stop; it ended 1 run and launched nothing more. Repeat the same command."),
            Value::Null,
            json!([]),
        ),
        (
            "run not kept",
            Report {
                exit: 5,
                remaining: 1,
                findings: vec![run_line.into()],
                unkept_line: Some(run_line.into()),
                ..Report::default()
            },
            Some("a/data changed while py:t ran. Prove again when nothing is editing the tree. Repeat the same command."),
            Value::Null,
            json!([]),
        ),
        (
            "receipt no longer held",
            Report {
                exit: 5,
                findings: vec![receipt_line.into()],
                unkept_line: Some(receipt_line.into()),
                ..Report::default()
            },
            Some("zone:a zut: the store refused its receipt: py:t no longer holds. Repeat the same command."),
            Value::Null,
            json!([]),
        ),
        (
            "failed run takes precedence",
            Report {
                exit: 1,
                stop_line: Some("ran fail py:u".into()),
                findings: vec![run_line.into()],
                unkept_line: Some(run_line.into()),
                ..Report::default()
            },
            None,
            json!("ran fail py:u"),
            json!(["a/data changed while py:t ran. Prove again when nothing is editing the tree."]),
        ),
        (
            "fault takes precedence",
            Report {
                exit: 4,
                faults: vec![ToolFault::new("git", "run git")],
                findings: vec![run_line.into()],
                unkept_line: Some(run_line.into()),
                ..Report::default()
            },
            None,
            Value::Null,
            json!(["a/data changed while py:t ran. Prove again when nothing is editing the tree."]),
        ),
    ];
    let mut failures = Vec::new();
    for (label, report, expected, stop, findings) in rows {
        let result = std::panic::catch_unwind(|| {
            let output: Value = serde_json::from_str(&report.json()).unwrap();
            assert_eq!(output["work_stopped"], json!(expected), "{label}");
            assert_eq!(output["stop_line"], stop, "{label}");
            assert_eq!(output["findings"], findings, "{label}");
            assert_eq!(report.work_stopped().as_deref(), expected, "{label}");
            let text = report.text();
            if let Some(expected) = expected {
                assert_eq!(text.lines().last(), Some(expected), "{label}");
                assert!(!text.lines().any(|line| line.starts_with("finding: ")), "{label}: {text}");
            } else {
                assert!(text.lines().any(|line| line == format!("finding: {run_line}")), "{label}: {text}");
            }
        });
        if result.is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
