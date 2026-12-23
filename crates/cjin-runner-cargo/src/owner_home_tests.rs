use super::owner_home;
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
        ("/top/app/Cargo.toml", Some("app-id".into())),
        ("/top/tool/Cargo.toml", Some("tool-id".into())),
        ("/top/other/Cargo.toml", None),
    ] {
        assert_eq!(owner_home(&meta, Path::new(manifest)), expected, "{manifest}");
    }
}
