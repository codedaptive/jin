// codechi:test zut
use super::stored_held::stored_held;
use cjin_cases::RunnerConfig;
use cjin_store::Inventories;
use std::collections::{BTreeMap, BTreeSet};
use store_memory::Memory;

#[test]
fn stored_held_collects_listed_tests_placed_in_path() {
    let mut failed = Vec::new();
    for (label, root, listings, placements, known, expected) in [
        ("root source", "tests", vec![("r:tests", "t1")], vec![("t1", "tests/a/b.rs", None)], vec![], Ok(vec!["t1"])),
        ("folder source", "tests", vec![("r:tests/a", "t1")], vec![("t1", "tests/a/b.rs", None)], vec![], Ok(vec!["t1"])),
        ("file source", "tests", vec![("r:tests/a/b.rs", "t1")], vec![("t1", "tests/a/b.rs", None)], vec![], Ok(vec!["t1"])),
        ("other file excluded", "tests", vec![("r:tests", "t1")], vec![("t1", "tests/a/other.rs", None)], vec![], Ok(vec![])),
        ("root does not hold path", "other", vec![("r:other", "t1")], vec![("t1", "tests/a/b.rs", None)], vec![], Ok(vec![])),
        ("nothing stored", "tests", vec![], vec![], vec![], Ok(vec![])),
        ("placement error", "tests", vec![("r:tests", "t1")], vec![], vec![], Err("placement error")),
        ("folder placement held by path", "tests", vec![("r:tests", "t1")], vec![("t1", "tests/a/", Some("tests/a/b.rs"))], vec![], Ok(vec!["t1"])),
        ("folder placement held by another file", "tests", vec![("r:tests", "t1")], vec![("t1", "tests/a/", Some("tests/a/other.rs"))], vec![], Ok(vec![])),
        ("folder placement with no holder", "tests", vec![("r:tests", "t1")], vec![("t1", "tests/a/", None)], vec![], Ok(vec![])),
        ("known placed in path", "tests", vec![], vec![], vec![("k1", ("tests/a/b.rs", false))], Ok(vec!["k1"])),
        ("known placed elsewhere", "tests", vec![], vec![], vec![("k1", ("tests/a/other.rs", false))], Ok(vec![])),
    ] {
        let row = std::panic::catch_unwind(|| {
            let db = Memory::default();
            for (source, id) in listings {
                db.save_inventory_needing(source, "key", &[], &[id.into()], &[], None).unwrap();
            }
            let runners = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec![root.into()], program: None }];
            let place = |id: &str| {
                if label == "placement error" { return Err("placement error".into()); }
                Ok(placements.iter().find(|(test, _, _)| *test == id).map(|(_, path, holder)| (path.to_string(), holder.map(String::from))))
            };
            let expected: Result<BTreeSet<String>, String> = expected.map(|ids| ids.into_iter().map(String::from).collect()).map_err(String::from);
            let known: BTreeMap<String, (String, bool)> = known.into_iter()
                .map(|(id, (file, product))| (id.to_string(), (file.to_string(), product))).collect();
            assert_eq!(stored_held(&db, &runners, &place, &known, "tests/a/b.rs"), expected, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
