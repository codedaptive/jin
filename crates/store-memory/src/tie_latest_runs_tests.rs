// codechi:test zut
use super::Memory;
use cjin_store::{Observations, RecordTime::At, SavedRun};

#[test]
fn tie_latest_runs_changes_only_the_last_run_per_key_of_the_named_test() {
    let memory = Memory::default();
    let run = |test, key| SavedRun {
        test, key, rows: &[], duration_ms: None, platform: "", outcome: "pass",
        reason: None, output: "", caller: "", group: None,
    };
    memory.save_runs(&[run("a", "one"), run("b", "one"), run("a", "one"), run("a", "two")], &[]).unwrap();
    assert_eq!(memory.tie_latest_runs("a"), Ok(2));
    let state = memory.0.lock().unwrap();
    for (test, key, expected) in [("a", "one", 4), ("a", "two", 4), ("b", "one", 2)] {
        let id = (test.into(), key.into());
        let last = state.runs[&id].last().unwrap();
        assert_eq!((state.index[&id].1, last.4, last.0.time), (expected, expected, At(expected)), "{id:?}");
    }
    let earlier = &state.runs[&("a".into(), "one".into())][0];
    assert_eq!((earlier.4, earlier.0.time), (1, At(1)));
}
