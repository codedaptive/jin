use super::target_src::target_src;
use serde_json::json;
use std::path::Path;

#[test]
fn source_matches_target_name_and_harness_kind_under_top() {
    let targets = [
        json!({"name": "suite", "kind": ["test"], "src_path": "/repo/pkg/tests/suite.rs"}),
        json!({"name": "suite", "kind": ["lib"], "src_path": "/repo/pkg/src/lib.rs"}),
        json!({"name": "outside", "kind": ["test"], "src_path": "/other/tests/outside.rs"}),
    ];
    for (kind, name, expected) in [
        ("test", "suite", Some("pkg/tests/suite.rs")),
        ("unit", "suite", Some("pkg/src/lib.rs")),
        ("bin", "suite", None),
        ("test", "outside", None),
    ] {
        assert_eq!(target_src(&targets, Path::new("/repo"), kind, name).as_deref(), expected, "{kind}/{name}");
    }
}
