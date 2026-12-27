// codechi:test zut
use crate::part::part;
use serde_json::json;

#[test]
fn renders_status_parts() {
    for (path, value, expected) in [
        ("index.state", json!("indexing"), "index.state indexing"),
        ("pendingChanges.modified", json!(12), "pendingChanges.modified 12"),
        ("rebuildInProgress", json!(true), "rebuildInProgress true"),
        ("layerBuild.state", json!("a, b"), "layerBuild.state \"a, b\""),
        ("notReadInTime", json!(["pendingChanges"]), "notReadInTime [\"pendingChanges\"]"),
        ("layerBuild.state", json!("a\nb\\c"), "layerBuild.state a\\nb\\\\c"),
        ("layerBuild.state", json!("a,\nb\\c"), "layerBuild.state \"a,\\nb\\\\c\""),
        ("layerBuild.state", json!("a\rb"), "layerBuild.state a\\rb"),
        ("layerBuild.state", json!("a\tb"), "layerBuild.state a\\tb"),
        ("completeness", json!({"reason": "a\nb"}), "completeness {\"reason\":\"a\\nb\"}"),
    ] {
        assert_eq!(part(path, &value), expected, "{path}: {value}");
    }
}
