// codechi:test zut
use super::remember_finished;
use crate::call_store::CallStore;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{MetFault, TestRun};
use std::collections::BTreeSet;
use store_memory::Memory;

macro_rules! remember_finished_rows {
    ($($name:ident: $faulted:expr, $output:literal, $expected:expr;)+) => {$ (
        #[test]
        fn $name() { remember_finished_row($faulted, $output, $expected); }
    )+};
}

remember_finished_rows! {
    unfaulted_remembers_both_cases: false, "", [BTreeSet::from(["p".into()]), BTreeSet::from(["p".into()])];
    faulted_remembers_only_finished_case: true, "running 2 tests\ntest a ... ok\ntest b ... ",
        [BTreeSet::from(["p".into()]), BTreeSet::new()];
    faulted_without_finished_cases_remembers_neither: true, "running 2 tests\ntest a ... ",
        [BTreeSet::new(), BTreeSet::new()];
}

fn remember_finished_row(faulted: bool, output: &str, expected: [BTreeSet<String>; 2]) {
    let cases = ["a", "b"].map(|name| TestCase {
        id: format!("cargo:{name}"), runner: "cargo".into(),
        kind: TestKind::Cargo { root: "crate".into(), kind: "lib".into(), target: "crate".into(), name: name.into() },
    });
    let run = TestRun {
        leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: None,
        fault: faulted.then(|| MetFault::new("cargo", "cargo test", "wait failed", "internal", std::time::Instant::now())),
        why: String::new(), output: output.into(), duration_ms: 0, rows: vec![], group: None, untracked: vec![],
    };
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let store = CallStore::new(&permit);
    let reads = Memory::default();
    remember_finished(&store, &run, &cases.each_ref(), &["a", "b"], &BTreeSet::from(["p".into()]));
    assert_eq!(store.programs(&reads, "cargo:a"), expected[0]);
    assert_eq!(store.programs(&reads, "cargo:b"), expected[1]);
}
