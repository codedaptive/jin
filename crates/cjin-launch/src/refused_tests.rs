// codechi:test zut
use crate::Launch;
use cjin_rows::Row;
use cjin_runner::{Ending, RunError, TestRun, Unkept};
use std::collections::BTreeSet;

#[test]
fn refused_partial_names_a_left_out_group_member() {
    let launch = Launch { left_out: BTreeSet::from(["src/a.rs".into(), "src/b.rs".into()]), ..Launch::default() };
    let base = std::time::Instant::now() - std::time::Duration::from_secs(10);
    for (label, ending, grouped) in [
        ("partial rows", Ending::Partial, false),
        ("unfinished group", Ending::Unfinished { message: "wait failed".into() }, true),
    ] {
        let kept = [("src/kept.rs", 1), ("src/a.rs", 4), ("src/b.rs", 2)].map(|(path, seconds)| {
            let row = Row::new(cjin_rows::STAT, path, "hash");
            let (rows, group) = if grouped && path == "src/b.rs" {
                (vec![], Some(("lib".into(), "hash".into(), vec![row])))
            } else { (vec![row], None) };
            Some(TestRun {
                started: std::time::UNIX_EPOCH, started_monotonic: base, ended_at: std::time::UNIX_EPOCH,
                ended_monotonic: base + std::time::Duration::from_secs(seconds),
                evidence: Default::default(), build_records: Default::default(), reason: None,
                input_gap: 0, outcome: "fail".into(), why: String::new(), output: String::new(),
                duration_ms: Some(1), file_duration_ms: None, rows, group, untracked: vec![], fault: None,
            })
        });
        let result = crate::refused::refused(&launch, Err(RunError::from(ending).with_kept(kept.into())));
        match result {
            Err(RunError { ending: Ending::LeftOut(path, at), .. }) => {
                assert_eq!(path, "src/b.rs", "{label}");
                assert_eq!(at, base + std::time::Duration::from_secs(2), "{label}");
            }
            other => panic!("{label}: unexpected result: {other:?}"),
        }
    }
}

#[test]
fn refused_keeps_a_pending_reason_or_kept_failure_over_a_left_out_read() {
    let launch = Launch { left_out: BTreeSet::from(["src/hidden.rs".into()]), ..Launch::default() };
    let failed = TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
        ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(), build_records: Default::default(),
        reason: None,
        input_gap: 0, outcome: "fail".into(), why: String::new(),
        output: String::new(), duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None,
        untracked: Vec::new(), fault: None,
    };
    let pending = |unkept, kept| RunError::from(Ending::Pending {
        message: "pending".into(), fault: None, tracer_fault: false, unkept, retry_on_change: None,
        reads: vec![Row::new(cjin_rows::STAT, "src/hidden.rs", "hash")],
    }).with_kept(kept);
    for (label, error, expected) in [
        ("nothing kept, no reason", pending(None, vec![None]), None),
        ("late reports", pending(Some(Unkept::LateReports), vec![]), Some(pending(Some(Unkept::LateReports), vec![]))),
        ("changed file", pending(Some(Unkept::Changed("x.py".into())), vec![]),
            Some(pending(Some(Unkept::Changed("x.py".into())), vec![]))),
        ("kept failure", pending(None, vec![Some(failed.clone())]), Some(pending(None, vec![Some(failed.clone())]))),
    ] {
        let before = std::time::Instant::now();
        let result = crate::refused::refused(&launch, Err(error));
        let after = std::time::Instant::now();
        if let Some(expected) = expected {
            assert_eq!(result, Err(expected), "{label}");
        } else {
            match result {
                Err(RunError { ending: Ending::LeftOut(path, at), .. }) => {
                    assert_eq!(path, "src/hidden.rs", "{label}");
                    assert!(before <= at && at <= after, "{label}");
                }
                other => panic!("{label}: unexpected result: {other:?}"),
            }
        }
    }
}
