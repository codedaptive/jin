use super::unkept_line;
use cjin_runner::{Ending, RunError, TestRun, Unkept};

#[test]
fn unkept_line_names_pending_entries_in_order() {
    let pending = |unkept| Err(RunError::from(Ending::Pending {
        message: "pending".into(), fault: None, tracer_fault: false,
        unkept, retry_on_change: None, reads: vec![],
    }));
    let first = pending(Some(Unkept::Changed("first.rs".into())));
    let second = pending(Some(Unkept::Changed("second.rs".into())));
    let late = pending(Some(Unkept::LateReports));
    let unchanged = pending(None);
    let passed = TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
        ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(), build_records: Default::default(),
        leftovers: vec![], input_gap: 0, outcome: "pass".into(), reason: None,
        why: String::new(), output: String::new(), duration_ms: Some(0), file_duration_ms: None, rows: vec![],
        group: None, fault: None, untracked: vec![],
    };
    let ok = Ok(passed.clone());
    let fail = TestRun { outcome: "fail".into(), ..passed };
    let reported = |attempt: Result<TestRun, RunError>| attempt.map_err(|error| error.with_kept(vec![Some(fail.clone())]));
    let first_failed = reported(pending(Some(Unkept::Changed("first.rs".into()))));
    let late_failed = reported(pending(Some(Unkept::LateReports)));
    let mut failed = Vec::new();
    for (label, entries, expected) in [
        ("no changed pending", vec![("a", None), ("b", Some(&unchanged)), ("c", Some(&ok))], None),
        ("first file and changed ids", vec![("a", Some(&first)), ("b", Some(&unchanged)), ("c", Some(&second)), ("d", Some(&ok))],
            Some("first.rs changed while a ran; tests left: a, c (2).")),
        ("one changed entry", vec![("a", Some(&first))], Some("first.rs changed while a ran; tests left: a (1).")),
        ("one late report", vec![("a", Some(&late))],
            Some("the system’s reports of changes during a came late (past 5 seconds); not kept, left to run: a.")),
        ("late reports in order", vec![("a", Some(&late)), ("b", Some(&unchanged)), ("c", Some(&late)), ("d", Some(&ok))],
            Some("the system’s reports of changes during a came late (past 5 seconds); not kept, left to run: a, c.")),
        ("a late failure is not left to run", vec![("a", Some(&late)), ("b", Some(&late_failed)), ("c", Some(&late))],
            Some("the system’s reports of changes during a came late (past 5 seconds); not kept, left to run: a, c.")),
        ("a changed failure is not left to run", vec![("a", Some(&first_failed)), ("b", Some(&second))],
            Some("first.rs changed while a ran; tests left: b (1).")),
        ("every late test reported keeps the cause", vec![("a", Some(&late_failed))],
            Some("the system’s reports of changes during a came late (past 5 seconds); not kept, how many tests are left is not yet known.")),
    ] {
        if std::panic::catch_unwind(|| assert_eq!(unkept_line(entries).as_deref(), expected, "{label}")).is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
