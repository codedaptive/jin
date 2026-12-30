// codechi:test zut
use crate::{Ending, RunError, TestRun};

#[test]
fn with_kept_replaces_the_run_slots() {
    let run = TestRun {
        leftovers: vec![], input_gap: 0, outcome: "pass".into(), reason: None,
        fault: None, why: String::new(), output: String::new(), duration_ms: Some(1), file_duration_ms: None,
        rows: vec![], group: None, untracked: vec![],
    };
    for (name, kept, expected) in [
        ("clear", vec![], vec![]),
        ("missing", vec![None, None], vec![None, None]),
        ("finished", vec![None, Some(run.clone())], vec![None, Some(run)]),
    ] {
        let error = RunError::from(Ending::Partial).with_kept(vec![None]).with_kept(kept);
        assert_eq!(error.kept, expected, "{name}");
    }
}
