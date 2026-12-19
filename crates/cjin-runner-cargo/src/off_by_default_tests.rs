// codechi:test zut
use super::off_by_default;
use serde_json::json;

#[test]
fn a_target_is_off_when_the_package_defaults_leave_a_required_feature_off() {
    let targets = json!([
        {"name": "main", "kind": ["test"], "required-features": ["test-seams"]},
        {"name": "integration", "kind": ["test"], "required-features": ["test-seams", "extra"]},
        {"name": "plain", "kind": ["test"]},
        {"name": "tool", "kind": ["bin"], "required-features": ["test-seams"]},
        {"name": "kit", "kind": ["lib"], "required-features": []},
    ]);
    for (features, off) in [
        (json!({"test-seams": [], "extra": []}), vec!["bin/tool", "test/integration", "test/main"]),
        (json!({"default": ["test-seams"], "test-seams": [], "extra": []}), vec!["test/integration"]),
        (json!({"default": ["seams"], "seams": ["test-seams", "dep/x"], "test-seams": ["extra"], "extra": []}), vec![]),
        (json!({}), vec!["bin/tool", "test/integration", "test/main"]),
    ] {
        let package = json!({"features": features, "targets": targets});
        assert_eq!(off_by_default(&package).into_iter().collect::<Vec<_>>(), off, "{features}");
    }
}
