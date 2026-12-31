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
        ("top root source", "", vec![("r:.", "t1")], vec![("t1", "tests/a/b.rs", None)], vec![], Ok(vec!["t1"])),
        ("old empty top key never mapped", "", vec![("r:", "t1")], vec![("t1", "tests/a/b.rs", None)], vec![], Ok(vec![])),
    ] {
        let row = std::panic::catch_unwind(|| {
            let db = Memory::default();
            for (source, id) in listings {
                db.save_inventory_needing(source, "key", &[], &[id.into()], &[], None, &[]).unwrap();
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

struct PresetInventories(BTreeMap<String, Vec<cjin_store::StoredInventory>>);

impl Inventories for PresetInventories {
    fn inventories_of(&self, source: &str) -> Result<Vec<cjin_store::StoredInventory>, String> {
        Ok(self.0.get(source).cloned().unwrap_or_default())
    }

    fn save_inventory_needing(
        &self, _source: &str, _key: &str, _rows: &[cjin_rows::Row], _tests: &[String], _ignored: &[String],
        _needs_features: Option<&BTreeMap<String, String>>,
        _: &[(String, String)],
    ) -> Result<(), String> {
        Ok(())
    }

    fn save_failed_inventory(
        &self, _source: &str, _key: &str, _rows: &[cjin_rows::Row], _failure: &str,
    ) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn stored_held_names_no_test_from_a_failed_listing() {
    let mut failed = Vec::new();
    for (label, listings, expected) in [
        ("failed listing names none of its tests", vec![("k1", "t1", Some("collection failed"))], vec![]),
        ("good listing beside a failed one still names its tests", vec![("k1", "t1", Some("collection failed")), ("k2", "t2", None)], vec!["t2"]),
    ] {
        let row = std::panic::catch_unwind(|| {
            let inventories = listings.into_iter().map(|(key, test, failure)| cjin_store::StoredInventory {
                key: key.into(), rows: vec![], tests: vec![test.into()], ignored: vec![],
                needs_features: None, failure: failure.map(String::from), test_files: vec![],
            }).collect();
            let db = PresetInventories(BTreeMap::from([("r:tests".into(), inventories)]));
            let runners = [RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["tests".into()], program: None }];
            let place = |id: &str| Ok(match id {
                "t1" | "t2" => Some(("tests/a/b.rs".into(), None)),
                _ => None,
            });
            let expected: BTreeSet<String> = expected.into_iter().map(String::from).collect();
            assert_eq!(stored_held(&db, &runners, &place, &BTreeMap::new(), "tests/a/b.rs"), Ok(expected), "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
