// codechi:test zut
use super::*;

#[test]
fn package_of_matches_the_manifest() {
    let meta = serde_json::json!({"packages": [
        {"manifest_path": "a/Cargo.toml", "name": "first", "id": "first-id"},
        {"manifest_path": "b/Cargo.toml", "name": "second", "id": "second-id"}
    ]});
    for (manifest, expected) in [
        ("b/Cargo.toml", Some(("second", "second-id"))),
        ("c/Cargo.toml", None),
    ] {
        assert_eq!(package_of(&meta, Path::new(manifest)), expected, "{manifest}");
    }
}
