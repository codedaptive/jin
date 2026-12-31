// codechi:test zut
use super::{sweep::sweep, State};
use cjin_rows::{Row, GROUP};
use cjin_store::StoredInventory;

#[test]
fn sweep_keeps_only_rooted_groups() {
    for (groups, roots, inventories, candidates, expected) in [
        (vec![("child", vec![])], vec!["child"], vec![], vec!["child"], vec!["child"]),
        (vec![("child", vec![])], vec![], vec!["child"], vec!["child"], vec!["child"]),
        (vec![("parent", vec!["child"]), ("child", vec![])], vec!["parent"], vec![],
            vec!["child", "parent"], vec!["child", "parent"]),
        (vec![("parent", vec!["child"]), ("child", vec![])], vec![], vec![],
            vec!["parent"], vec![]),
        (vec![("alive", vec!["child"]), ("dead", vec!["child"]), ("child", vec![])], vec!["alive"], vec![],
            vec!["child", "dead"], vec!["alive", "child"]),
    ] {
        let key = |name: &str| (name.to_string(), "hash".to_string());
        let row = |name: &str| Row::new(GROUP, name, "hash");
        let mut state = State::default();
        for (name, members) in groups {
            state.groups.insert(key(name), members.into_iter().map(row).collect());
        }
        if !roots.is_empty() {
            state.rows.insert(key("root"), roots.into_iter().map(row).collect::<Vec<_>>().into());
        }
        if !inventories.is_empty() {
            state.inventories.insert(key("inventory"), (1, StoredInventory {
                key: "inventory".into(), rows: inventories.into_iter().map(row).collect(),
                tests: vec![], ignored: vec![], needs_features: None, failure: None, test_files: vec![],
            }));
        }
        sweep(&mut state, candidates.into_iter().map(key).collect());
        let mut actual: Vec<_> = state.groups.keys().map(|(name, _)| name.as_str()).collect();
        actual.sort_unstable();
        assert_eq!(actual, expected);
    }
}
