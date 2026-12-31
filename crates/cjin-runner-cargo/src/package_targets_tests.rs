// codechi:test zut
use super::package_targets;
use serde_json::json;
use std::collections::BTreeSet;

#[test]
fn package_targets_keeps_only_harnesses_cargo_test_runs() {
    let package = json!({"targets": [
        {"name": "a", "kind": ["test"], "test": true},
        {"name": "skip", "kind": ["test"], "test": false},
        {"name": "kit", "kind": ["lib"]},
        {"name": "x", "kind": ["bin"]},
        {"name": "demo", "kind": ["example"]}
    ]});
    assert_eq!(package_targets(&package), BTreeSet::from(["bin/x".into(), "test/a".into(), "unit/kit".into()]));
}
