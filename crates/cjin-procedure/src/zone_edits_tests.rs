use super::zone_edits;
use cjin_store::{Receipt, Receipts};
use std::collections::BTreeMap;
use store_memory::Memory;

#[test]
fn changes_since_the_first_matching_zone_receipt() {
    let store = Memory::default();
    let levels = ["zut".into(), "zit".into()];
    for (level, code, state) in [("zut", "both", "first"), ("zit", "both", "later"), ("zit", "second", "old")] {
        store.save_receipt(&Receipt {
            node: "zone:a".into(), level: level.into(), code: code.into(), complete: true,
            files: BTreeMap::from([("a".into(), state.into())]), outside: BTreeMap::new(),
            children: vec![], tests: vec![],
        }).unwrap();
    }
    for (label, code, now, expected) in [
        ("changed at first level", "both", vec![("a", "new")], vec![("a", "first", "new")]),
        ("deleted", "both", vec![], vec![("a", "first", "-")]),
        ("added", "both", vec![("a", "first"), ("b", "new")], vec![("b", "-", "new")]),
        ("second level only", "second", vec![("a", "new")], vec![("a", "old", "new")]),
        ("unknown code", "missing", vec![("a", "new")], vec![]),
        ("unchanged", "both", vec![("a", "first")], vec![]),
    ] {
        let now = now.into_iter().map(|(file, state)| (file.into(), state.into())).collect();
        let actual = zone_edits(&store, &levels, "zone:a", code, &now).unwrap();
        assert_eq!(actual.iter().map(|(f, a, b)| (f.as_str(), a.as_str(), b.as_str())).collect::<Vec<_>>(),
            expected, "{label}");
    }
}
