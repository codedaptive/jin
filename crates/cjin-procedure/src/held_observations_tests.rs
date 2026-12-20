// codechi:test zut
use super::held_observations;
use cjin_store::{Deadline, Observations, SavedRun};
use std::time::Duration;
use store_memory::Memory;

#[test]
fn held_observations_by_store_state() {
    let stored = Memory::default();
    stored.save_run(&SavedRun {
        test: "t", key: "k", rows: &[], duration_ms: 1, platform: "local",
        outcome: "pass", output: "", caller: "", group: None,
    }).unwrap();
    let expired = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    for (label, memory, expected) in [("readable", &stored, vec!["1"]), ("unusable", &expired, vec![])] {
        let held = held_observations(memory, &["t".into()]).unwrap();
        let ids: Vec<&str> = held.values().flatten().map(|obs| obs.id.as_str()).collect();
        assert_eq!(ids, expected, "{label}");
    }
}
