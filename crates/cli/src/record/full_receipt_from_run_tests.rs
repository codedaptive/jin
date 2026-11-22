use std::path::PathBuf;

use receipts::{CoverEntry, EntryContent, Number, Outcome, RunScope, ScrubContext, Verdict};
use runners::{CheckRun, CoveredCode};

use super::fixture_check::check;
use super::{full_receipt_from_run, RunInputs};

#[test]
fn full_receipt_from_run_carries_the_numbers_and_replaces_and_no_reproduces() {
    let covered = CoveredCode {
        entries: vec![CoverEntry { path: "src/a.rs".into(), content: EntryContent::File { executable: false, bytes: "a".into() } }],
        hash: "feed".into(),
    };
    let run = CheckRun {
        outcome: Outcome { verdict: Verdict::Proven, reason: String::new(), exit_code: Some(0) },
        entries: Vec::new(),
        report: None,
        code_before: Some("c0de".into()),
        code_after: Some("c0de".into()),
        missing: Vec::new(),
        results_file: None,
    };
    let speed = Number { name: "speed".into(), value: 100.0, unit: "ops".into() };
    let inputs = RunInputs {
        scope: RunScope::Whole,
        started_ms: 1_700_000_000_000,
        platform: "linux-x86_64".into(),
        machine: "a1b2c3d4e5f6".into(),
        tools: Default::default(),
        commit: Some("9f3e".into()),
        clean: Some(true),
        sealed: false,
        earlier_list: None,
        replaces: vec!["0123456789abcdef".into()],
        numbers: vec![speed.clone()],
        log: b"speed=100 ops\n".to_vec(),
        scrub: ScrubContext { repo_root: PathBuf::from("/repo"), host_name: "box".into(), env_values: Vec::new() },
    };
    let full = full_receipt_from_run(&check(), &[], &covered, &run, &inputs).expect("the cover reads");
    assert_eq!(
        (full.numbers, full.replaces, full.reproduces, full.receipt.id),
        (vec![speed], vec!["0123456789abcdef".to_string()], None, String::new())
    );
}
