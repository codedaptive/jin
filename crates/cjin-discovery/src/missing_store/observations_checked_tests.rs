// codechi:test zut
use super::MissingStore;
use cjin_store::{Deadline, Observations, Recorded, SavedRun};
use std::time::Duration;
use store_memory::Memory;

#[test]
fn observations_checked_by_store_state() {
    let stored = Memory::default();
    stored.save_run(&SavedRun {
        test: "t", key: "k", rows: &[], duration_ms: Some(1), platform: "local",
        outcome: "pass", reason: None, output: "", caller: "", group: None,
    }, &[]).unwrap();
    let expired = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    for (label, memory, ids, unusable) in [
        ("usable store", &stored, Some(vec![String::from("1")]), false),
        ("store unusable", &expired, None, true),
    ] {
        let store = MissingStore::new(memory);
        let found = store.observations_checked(&["t".into()]).map(|map| {
            map.into_values().flatten().map(|record| match record {
                Recorded::Read(o) => o.id,
                Recorded::Damaged(d) => d.id,
            }).collect::<Vec<_>>()
        });
        assert_eq!(found, ids, "{label}");
        assert_eq!(store.unusable(), unusable, "{label}");
    }
}
