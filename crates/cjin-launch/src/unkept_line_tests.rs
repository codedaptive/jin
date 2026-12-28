use super::unkept_line;
use cjin_runner::{Ending, RunError, TestRun};

#[test]
fn unkept_line_counts_only_changed_pending_entries_in_order() {
    let pending = |changed: Option<&str>| Err(RunError::from(Ending::Pending {
        message: "pending".into(), fault: None, tracer_fault: false,
        changed: changed.map(str::to_owned), retry_on_change: None, reads: vec![],
    }));
    let first = pending(Some("first.rs"));
    let second = pending(Some("second.rs"));
    let unchanged = pending(None);
    let ok = Ok(TestRun {
        leftovers: vec![], input_gap: 0, outcome: "pass".into(), reason: None,
        why: String::new(), output: String::new(), duration_ms: 0, rows: vec![],
        group: None, fault: None, untracked: vec![],
    });
    let mut failed = Vec::new();
    for (label, entries, expected) in [
        ("no changed pending", vec![("a", None), ("b", Some(&unchanged)), ("c", Some(&ok))], None),
        ("first file and changed ids", vec![("a", Some(&first)), ("b", Some(&unchanged)), ("c", Some(&second)), ("d", Some(&ok))],
            Some("first.rs changed while a ran; tests left: a, c (2).")),
        ("one changed entry", vec![("a", Some(&first))], Some("first.rs changed while a ran; tests left: a (1).")),
    ] {
        if std::panic::catch_unwind(|| assert_eq!(unkept_line(entries).as_deref(), expected, "{label}")).is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
