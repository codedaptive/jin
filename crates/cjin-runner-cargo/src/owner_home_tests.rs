use super::OwnerHome;
use std::path::Path;

#[test]
fn in_meta() {
    let meta = serde_json::json!({
        "workspace_members": ["app-id"],
        "packages": [
            {"name":"app", "id":"app-id", "manifest_path":"/top/app/Cargo.toml"},
            {"name":"tool", "id":"tool-id", "manifest_path":"/top/tool/Cargo.toml"}
        ]
    });
    for (manifest, expected) in [
        ("/top/app/Cargo.toml", Some(OwnerHome::Member)),
        ("/top/tool/Cargo.toml", Some(OwnerHome::Dependency("tool-id".into()))),
        ("/top/other/Cargo.toml", None),
    ] {
        assert_eq!(OwnerHome::in_meta(&meta, Path::new(manifest)), expected, "{manifest}");
    }
}
