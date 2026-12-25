// codechi:test zut
use crate::unreached_roots::unreached_roots;
use cjin_cases::RunnerConfig;
use cjin_store::StoredInventory;
use std::collections::HashMap;

#[test]
fn names_only_unvisited_fresh_roots_in_config_order() {
    let configs = [
        RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["z".into(), "a".into()], program: None },
        RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None },
    ];
    let stored = StoredInventory { key: "k".into(), rows: vec![], tests: vec![], ignored: vec![], needs_features: None };
    for (row, remaining, expected) in [
        ("visited", HashMap::new(), vec![]),
        ("ordered", [("r:a".into(), None), ("s:a".into(), None), ("s:z".into(), None)].into(), vec!["s:z", "s:a", "r:a"]),
        ("mixed", [("s:a".into(), Some(stored)), ("r:a".into(), None)].into(), vec!["r:a"]),
    ] {
        assert_eq!(unreached_roots(&configs, &remaining), expected, "{row}");
    }
}
