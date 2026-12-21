// codechi:test zut
use super::off_by_default;
use serde_json::json;
use std::path::Path;

#[test]
fn a_target_is_off_when_the_package_defaults_leave_a_required_feature_off() {
    let targets = json!([
        {"name": "main", "src_path": "/repo/kit/tests/main.rs", "kind": ["test"], "required-features": ["test-seams"]},
        {"name": "integration", "src_path": "/repo/kit/tests/integration.rs", "kind": ["test"], "test": false, "required-features": ["test-seams", "extra"]},
        {"name": "plain", "kind": ["test"]},
        {"name": "tool", "src_path": "/repo/kit/src/bin/tool.rs", "kind": ["bin"], "test": true, "required-features": ["test-seams"]},
        {"name": "kit", "kind": ["lib"], "required-features": []},
    ]);
    let paths = json!({"kit::main": "kit/tests", "kit::tool": "kit/src/bin"});
    let other = json!([
        {"name": "root", "kind": ["test"], "required-features": ["x"], "src_path": "/repo/root.rs"},
        {"name": "outside", "kind": ["test"], "required-features": ["x"], "src_path": "/elsewhere/x.rs"},
        {"name": "missing", "kind": ["test"], "required-features": ["x"]},
    ]);
    for (targets, features, off, named, expected) in [
        (&targets, json!({"test-seams": [], "extra": []}), vec!["bin/tool", "test/integration", "test/main"], vec!["kit::main", "kit::tool"], paths.clone()),
        (&targets, json!({"default": ["test-seams"], "test-seams": [], "extra": []}), vec!["test/integration"], vec![], json!({})),
        (&targets, json!({"default": ["seams"], "seams": ["test-seams", "dep/x"], "test-seams": ["extra"], "extra": []}), vec![], vec![], json!({})),
        (&targets, json!({}), vec!["bin/tool", "test/integration", "test/main"], vec!["kit::main", "kit::tool"], paths.clone()),
        (&other, json!({}), vec!["test/missing", "test/outside", "test/root"],
            vec!["kit::missing", "kit::outside", "kit::root"], json!({"kit::root": ""})),
    ] {
        let package = json!({"name": "kit", "features": features, "targets": targets});
        let (keys, names, folders) = off_by_default(&package, Path::new("/repo"));
        assert_eq!(keys.into_iter().collect::<Vec<_>>(), off, "{features}");
        assert_eq!(names, named, "{features}");
        assert_eq!(json!(folders), expected, "{features} {targets}");
    }
}
