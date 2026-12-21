// codechi:test zut
use crate::stored_owners::stored_owners;
use cjin_rows::Row;
use cjin_store::{Observations, SavedRun};
use std::collections::BTreeSet;
use store_memory::Memory;

fn save(store: &Memory, test: &str, key: &str, file: &str, candidate: bool) {
    let rows = [Row::isolation(file, &BTreeSet::new(), candidate)];
    store.save_run(&SavedRun {
        test, key, rows: &rows, duration_ms: 1, platform: "local",
        outcome: "fail", output: "", caller: "", group: None,
    }).unwrap();
}

#[test]
fn stored_owners_names_the_file_the_newest_run_was_launched_from() {
    let store = Memory::default();
    save(&store, "named", "k1", "a/src/it_tests.rs", false);
    save(&store, "candidate", "k1", "a/src/lib_tests.rs", true);
    save(&store, "folder", "k1", "a/src/", false);
    save(&store, "moved", "k1", "a/src/it_tests.rs", false);
    save(&store, "moved", "k2", "a/src/", false);
    let tests: Vec<String> = ["named", "candidate", "folder", "moved", "never"].map(String::from).to_vec();
    let owners = stored_owners(&store, &tests).unwrap();
    for (test, expected) in [
        ("named", Some("a/src/it_tests.rs")),
        ("candidate", Some("a/src/lib_tests.rs")),
        ("folder", None),
        ("moved", None),
        ("never", None),
    ] {
        assert_eq!(owners.get(test).map(String::as_str), expected, "{test}");
    }
    assert!(stored_owners(&store, &[]).unwrap().is_empty());
}
