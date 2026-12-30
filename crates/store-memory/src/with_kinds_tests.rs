// codechi:test zut
use super::Memory;
use cjin_store::{Observations, SavedRun, StoredOutcome};

#[test]
fn handles_judge_the_same_run_by_their_own_kinds() {
    let memory = Memory::default();
    let run = SavedRun {
        test: "r:test", key: "k", rows: &[], duration_ms: Some(1), platform: "local",
        outcome: "error", reason: None, caller: "", group: None,
        output: "the test was skipped when run, so it proves nothing",
    };
    let ids = memory.save_runs_made_with(&[run], "other", "root", &[("tool".into(), "1".into())], &[]).unwrap();
    let swift = memory.clone().with_kinds([("r".into(), "swift".into())].into());
    for (handle, expected) in [(swift, StoredOutcome::Skip), (memory, StoredOutcome::Result("error".into()))] {
        assert_eq!(handle.observation_of(&ids[0]).unwrap().unwrap().outcome, expected);
    }
}

#[test]
fn reopened_handle_keeps_runner_kinds() {
    let memory = Memory::default().with_kinds([("r".into(), "swift".into())].into()).reopen();
    let run = SavedRun {
        test: "r:test", key: "k", rows: &[], duration_ms: Some(1), platform: "local",
        outcome: "error", reason: None, caller: "", group: None,
        output: "the test was skipped when run, so it proves nothing",
    };
    let ids = memory.save_runs_made_with(&[run], "other", "root", &[], &[]).unwrap();
    assert_eq!(memory.observation_of(&ids[0]).unwrap().unwrap().outcome, StoredOutcome::Skip);
}
