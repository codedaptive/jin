use super::MissingStore;
use cjin_rows::{Row, LIST, WT};
use cjin_runner::BuildRecords;
use std::time::{Instant, SystemTime};
use store_memory::Memory;

#[test]
fn open_listing_draft_keeps_its_start_and_the_listed_then_build_reads() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory).with_settlement(&memory);
    let started = (SystemTime::now(), Instant::now());
    let ended = (Instant::now(), SystemTime::now());
    let folders = vec![Row::new(LIST, "a", "before"), Row::new(LIST, "a/sub", "walk")];
    let listed = [Row::new(WT, "a/input", "v1"), Row::new(WT, "a", "dir"), Row::new(LIST, "a", "after")];
    store.open_listing_draft("py:a", started, ended, folders, (&listed, Default::default()), &|| None, || BuildRecords {
        reads: vec![
            ("one".into(), "artifact".into(), vec![
                Row::new(WT, "a/first", "v2"), Row::new(LIST, "a/sub", "after"), Row::new(LIST, "shared", "build"),
            ]),
            ("two".into(), "artifact".into(), vec![Row::new(WT, "a/second", "v3")]),
        ],
        writes: vec![],
    }).unwrap();
    let attempt = store.take_listing_draft("py:a").unwrap();
    assert_eq!(attempt.started, started);
    assert_eq!((attempt.ended_monotonic, attempt.ended_at), ended);
    assert_eq!(attempt.reads, [
        Row::new(WT, "a/input", "v1"), Row::new(WT, "a", "dir"),
        Row::new(WT, "a/first", "v2"), Row::new(LIST, "shared", "build"), Row::new(WT, "a/second", "v3"),
        Row::new(LIST, "a", "before"), Row::new(LIST, "a/sub", "walk"),
    ]);
}
