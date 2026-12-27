// codechi:test zut
use crate::Launch;
use cjin_rows::Row;
use cjin_runner::{Ending, RunError, TestRun};
use std::collections::BTreeSet;

#[test]
fn refused_partial_names_a_left_out_group_member() {
    let launch = Launch { left_out: BTreeSet::from(["src/hidden.rs".into()]), ..Launch::default() };
    let kept = TestRun {
        reason: None,
        leftovers: vec![], input_gap: 0, outcome: "fail".into(), why: String::new(),
        output: String::new(), duration_ms: 1, rows: vec![],
        group: Some(("lib".into(), "hash".into(), vec![Row::new(cjin_rows::STAT, "src/hidden.rs", "hash")])),
        untracked: Vec::new(), fault: None,
    };
    let fault = cjin_runner::MetFault::new("pytest", "pytest", "wait failed", "internal", std::time::Instant::now());
    for error in [
        RunError::from(Ending::Partial).with_kept(vec![None, Some(kept.clone())]),
        RunError::from(Ending::Unfinished {
            message: "pytest: pytest: wait failed: no result; the next call runs it".into(),
        }).with_kept(vec![None, Some(kept.clone())]).with_fault(Some(fault.clone())),
    ] {
        assert_eq!(crate::refused::refused(&launch, Err(error)), Err(RunError::from(Ending::LeftOut("src/hidden.rs".into()))));
    }
}
