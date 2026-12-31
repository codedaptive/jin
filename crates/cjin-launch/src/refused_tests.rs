// codechi:test zut
use crate::Launch;
use cjin_rows::Row;
use cjin_runner::{RunError, TestRun};
use std::collections::BTreeSet;

#[test]
fn refused_partial_names_a_left_out_group_member() {
    let launch = Launch { left_out: BTreeSet::from(["src/hidden.rs".into()]), ..Launch::default() };
    let kept = TestRun {
        reason: None,
        leftovers: vec![], input_gap: 0, outcome: "fail".into(), why: String::new(),
        output: String::new(), duration_ms: 1, rows: vec![],
        group: Some(("lib".into(), "hash".into(), vec![Row::new(cjin_rows::STAT, "src/hidden.rs", "hash")])),
        untracked: Vec::new(),
    };
    assert_eq!(
        crate::refused::refused(&launch, Err(RunError::Partial(vec![None, Some(kept)]))),
        Err(RunError::LeftOut("src/hidden.rs".into())),
    );
}
