// codechi:test zut
use super::init_readers::init_readers;
use cjin_rows::{Row, WT};
use cjin_store::{Observations, SavedRun};
use std::collections::BTreeSet;
use store_memory::Memory;

fn run<'a>(test: &'a str, key: &'a str, rows: &'a [Row]) -> SavedRun<'a> {
    SavedRun { test, key, rows, duration_ms: Some(1), platform: "test", outcome: "pass", reason: None, output: "", caller: "test", group: None }
}

#[test]
fn init_readers_collects_readers_of_each_path() {
    let mut failed = Vec::new();
    for (label, path, expected) in [
        ("reader once across hashes", "tests/b.rs", vec!["t1"]),
        ("other reader only", "tests/other.rs", vec!["t2"]),
        ("no readers", "tests/nobody.rs", vec![]),
    ] {
        let row = std::panic::catch_unwind(|| {
            let db = Memory::default();
            let b1 = [Row::new(WT, "tests/b.rs", "hash1")];
            let b2 = [Row::new(WT, "tests/b.rs", "hash2")];
            let other = [Row::new(WT, "tests/other.rs", "hash3")];
            db.save_runs(&[run("t1", "k1", &b1), run("t1", "k2", &b2), run("t2", "k3", &other)], &[]).unwrap();
            let paths: BTreeSet<String> = [path.to_string()].into_iter().collect();
            let readers = init_readers(&db, &paths).unwrap();
            let expected: BTreeSet<String> = expected.into_iter().map(String::from).collect();
            assert_eq!(readers.get(path).cloned().unwrap_or_default(), expected, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
