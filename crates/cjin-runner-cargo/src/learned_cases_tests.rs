// codechi:test zut
use super::learned_cases;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{MetFault, TestRun};

macro_rules! learned_cases_rows {
    ($($name:ident: $faulted:expr, $output:literal, $expected:expr;)+) => {$ (
        #[test]
        fn $name() { learned_cases_row($faulted, $output, &$expected); }
    )+};
}

learned_cases_rows! {
    unfaulted_learns_every_case: false, "", ["cargo:a", "cargo:b"];
    faulted_learns_only_finished_cases: true, "running 2 tests\ntest a ... ok\ntest b ... ", ["cargo:a"];
    faulted_learns_nothing_without_finished_cases: true, "running 2 tests\ntest a ... ", [];
}

fn learned_cases_row(faulted: bool, output: &str, expected: &[&str]) {
    let cases = ["a", "b"].map(|name| TestCase {
        id: format!("cargo:{name}"), runner: "cargo".into(),
        kind: TestKind::Cargo { root: "crate".into(), kind: "lib".into(), target: "crate".into(), name: name.into() },
    });
    let clock = std::time::Instant::now();
    let run = TestRun {
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
        evidence: Default::default(), build_records: Default::default(),
        leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: None,
        fault: faulted.then(|| MetFault::new("cargo", "cargo test", "wait failed", "internal", std::time::Instant::now())),
        why: String::new(), output: output.into(), duration_ms: Some(0), file_duration_ms: None, rows: vec![], group: None, untracked: vec![],
    };
    let learned = learned_cases(&run, &cases.each_ref(), &["a", "b"]);
    assert_eq!(learned.iter().map(|case| case.id.as_str()).collect::<Vec<_>>(), expected);
}
