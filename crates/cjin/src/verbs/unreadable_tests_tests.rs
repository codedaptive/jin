// codechi:test zut
use super::unreadable_tests::unreadable_tests;
use cjin_cases::RunnerConfig;
use cjin_rows::{Row, WT};
use cjin_store::{Inventories, Observations, SavedRun};
use std::collections::{BTreeMap, BTreeSet};
use store_memory::Memory;

#[test]
fn unreadable_tests_combines_listed_readers_and_known() {
    let mut failed = Vec::new();
    for (label, placement_fails, expected) in [
        ("listed, reader and known", false, Ok(vec!["r:tests/test_a.py::listed_only", "r:tests/test_b.py::reader", "r:tests/test_a.py::known", "r:tests/::folder_held"])),
        ("placement error", true, Err("placement error")),
    ] {
        let row = std::panic::catch_unwind(|| {
            let db = Memory::default();
            db.save_inventory_needing(
                "r:tests", "key", &[],
                &["r:tests/test_a.py::listed_only".into(), "r:tests/test_c.py::other".into(), "r:tests/::folder_held".into()],
                &[], None, &[],
            ).unwrap();
            let rows = [Row::new(WT, "tests/test_a.py", "hash")];
            db.save_runs(&[SavedRun {
                test: "r:tests/test_b.py::reader", key: "key", rows: &rows, duration_ms: Some(1),
                platform: "test", outcome: "pass", reason: None, output: "", caller: "test", group: None,
            }], &[]).unwrap();
            let runners = [RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["tests".into()], program: None }];
            let known = BTreeMap::from([("r:tests/test_a.py::known".into(), ("tests/test_a.py".into(), false))]);
            let place = |id: &str| {
                if placement_fails { return Err("placement error".into()); }
                Ok(match id {
                    "r:tests/test_a.py::listed_only" => Some(("tests/test_a.py".into(), None)),
                    "r:tests/test_c.py::other" => Some(("tests/test_c.py".into(), None)),
                    "r:tests/::folder_held" => Some(("tests/".into(), Some("tests/test_a.py".into()))),
                    _ => None,
                })
            };
            let expected: Result<BTreeSet<String>, String> = expected
                .map(|ids| ids.into_iter().map(String::from).collect()).map_err(String::from);
            assert_eq!(unreadable_tests(&db, &runners, &place, &known, "tests/test_a.py"), expected, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
