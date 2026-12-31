// codechi:test zut
use super::held_error::held_error;
use cjin_runner::{Ending, MetFault, RunError, StopKind, Unkept};
use std::time::{Duration, Instant};

#[test]
fn a_held_reason_yields_only_to_an_unmarked_told_cut() {
    let met = Instant::now();
    let wait = MetFault::new("x", "x", "wait failed", "internal", met);
    let mark = MetFault::new("x", "x", "mark failed", "internal", met);
    let limit = Duration::from_secs(3);
    let held = |unkept: Unkept| RunError::from(Ending::Pending {
        message: "held".into(), fault: None, tracer_fault: false, unkept: Some(unkept), retry_on_change: None, reads: Vec::new(),
    });
    let late = held(Unkept::LateReports);
    let changed = held(Unkept::Changed("src/x.py".into()));
    let told = RunError::from(Ending::Bounded {
        message: super::stop_message("p:test", limit, StopKind::Ended), stop: StopKind::Ended,
    }).with_kept(vec![None, None]);
    let mut failed = Vec::new();
    for (label, reason, cut, fault, marked, expected, faults) in [
        ("bound cut, late reports", &late, Some(StopKind::Bound), None, None, &late, vec![]),
        ("bound cut, changed input", &changed, Some(StopKind::Bound), None, None, &changed, vec![]),
        ("told outranks", &late, Some(StopKind::Ended), Some(wait.clone()), None, &told, vec![wait.clone()]),
        ("mark holds a told cut", &late, Some(StopKind::Ended), Some(wait.clone()), Some(mark.clone()), &late,
            vec![wait.clone(), mark.clone()]),
        ("no cut, wait fault", &late, None, Some(wait.clone()), None, &late, vec![wait.clone()]),
    ] {
        let row = std::panic::catch_unwind(|| {
            let mut expected = expected.clone();
            expected.faults = faults;
            assert_eq!(held_error("p:test", limit, 2, reason.clone(), cut, fault, marked), expected, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
