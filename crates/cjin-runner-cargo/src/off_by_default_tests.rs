// codechi:test zut
use super::off_by_default;
use serde_json::json;

#[test]
fn a_target_is_off_when_the_package_defaults_leave_a_required_feature_off() {
    let targets = json!([
        {"name": "main", "kind": ["test"], "required-features": ["test-seams"]},
        {"name": "integration", "kind": ["test"], "test": false, "required-features": ["test-seams", "extra"]},
        {"name": "plain", "kind": ["test"]},
        {"name": "tool", "kind": ["bin"], "test": true, "required-features": ["test-seams"]},
        {"name": "kit", "kind": ["lib"], "required-features": []},
    ]);
    for (features, off, named) in [
        (json!({"test-seams": [], "extra": []}), vec!["bin/tool", "test/integration", "test/main"], vec!["kit::main", "kit::tool"]),
        (json!({"default": ["test-seams"], "test-seams": [], "extra": []}), vec!["test/integration"], vec![]),
        (json!({"default": ["seams"], "seams": ["test-seams", "dep/x"], "test-seams": ["extra"], "extra": []}), vec![], vec![]),
        (json!({}), vec!["bin/tool", "test/integration", "test/main"], vec!["kit::main", "kit::tool"]),
    ] {
        let package = json!({"name": "kit", "features": features, "targets": targets});
        let (keys, names) = off_by_default(&package);
        assert_eq!(keys.into_iter().collect::<Vec<_>>(), off, "{features}");
        assert_eq!(names, named, "{features}");
    }
}
