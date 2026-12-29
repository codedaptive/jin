// codechi:test zut
use super::learned_group;
use cjin_rows::Row;
use cjin_runner::{Ending, MetFault, RunError, StopKind, TestRun};
use std::collections::BTreeSet;
use std::time::Instant;

#[test]
fn a_cut_leaves_the_run_as_it_was() {
    let wt = |name: &str, hash: &str| Row::new("wt", name, hash);
    let group = |hash: &str| Row::new("group", "build:cargo:p", hash);
    let run = |rows: Vec<Row>, group: Option<(&str, Vec<Row>)>| TestRun {
        reason: None, output: String::new(), outcome: "passed".into(), duration_ms: 1, why: String::new(),
        leftovers: vec![], input_gap: 0, rows, untracked: vec![], fault: None,
        group: group.map(|(hash, members)| ("build:cargo:p".into(), hash.into(), members)),
    };
    let (a, b, shared, old) = (wt("a/src/lib.rs", "1"), wt("b/src/lib.rs", "2"), wt("shared.rs", "3"), wt("old.rs", "0"));
    let read = wt("read.txt", "4");
    let bare = run(vec![read.clone()], None);
    let grouped = run(vec![group("4a354ec175d4b11695886b3bba64eb8a"), read.clone()],
        Some(("4a354ec175d4b11695886b3bba64eb8a", vec![old])));
    let learned = run(vec![group("af1031d880a233612e141d4e4f8c3c58"), read],
        Some(("af1031d880a233612e141d4e4f8c3c58", vec![a.clone(), b.clone(), shared.clone()])));
    let cut = RunError::from(Ending::Bounded {
        message: "cargo metadata was stopped at the bound --within gave this invocation. Give a larger --within, or none.".into(),
        stop: StopKind::Bound,
    }).with_fault(Some(MetFault::new("cargo", "cargo metadata", "not installed", "tool-missing", Instant::now())));
    let first = Ok(Some(vec![shared.clone(), a]));
    for (name, before, answers, expected, after) in [
        ("every program answers", &bare, vec![first.clone(), Ok(Some(vec![b.clone(), shared]))], Ok(BTreeSet::new()), &learned),
        ("the first is untold, the second answers", &bare, vec![Ok(None), first.clone()], Ok(BTreeSet::from(["0".into()])), &learned),
        ("the second is cut, no group yet", &bare, vec![first.clone(), Err(cut.clone())], Err(cut.clone()), &bare),
        ("the second is cut, a group already", &grouped, vec![first, Err(cut.clone())], Err(cut), &grouped),
        ("no programs, no group yet", &bare, vec![], Ok(BTreeSet::new()), &bare),
        ("no programs, a group already", &grouped, vec![], Ok(BTreeSet::new()), &grouped),
    ] {
        let mut run = before.clone();
        let programs: BTreeSet<String> = (0..answers.len()).map(|at| at.to_string()).collect();
        let result = learned_group(&mut run, "p", &programs,
            |program| answers[program.parse::<usize>().unwrap()].clone(), || vec![b.clone()]);
        assert_eq!(result, expected, "{name}");
        assert_eq!(&run, after, "{name}");
    }
}
