// codechi:test zut
use crate::stored_or_folder::stored_or_folder;
use cjin_rows::Row;
use cjin_store::{Observations, SavedRun};
use std::collections::{BTreeMap, BTreeSet};
use store_memory::Memory;

#[test]
fn only_folder_owners_take_the_newest_stored_file() {
    let store = Memory::default();
    for (test, key, file) in [("file", "k1", "a/old.rs"), ("folder", "k1", "b/old.rs"), ("folder", "k2", "b/new.rs")] {
        store.save_run(&SavedRun {
            test, key, rows: &[Row::isolation(file, &BTreeSet::new(), false)], duration_ms: 1,
            platform: "local", outcome: "fail", output: "", caller: "", group: None,
        }).unwrap();
    }
    let owners = stored_or_folder(&store, BTreeMap::from([
        ("file".into(), "a/current.rs".into()),
        ("folder".into(), "b/".into()),
        ("never".into(), "c/".into()),
    ])).unwrap();
    for (test, expected) in [("file", "a/current.rs"), ("folder", "b/new.rs"), ("never", "c/")] {
        assert_eq!(owners[test], expected, "{test}");
    }
}
