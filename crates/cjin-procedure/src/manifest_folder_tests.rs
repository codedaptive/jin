use crate::manifest_folder::manifest_folder;

#[test]
fn manifest_folder_for_changed_files() {
    for (file, expected) in [
        ("Cargo.toml", Some(".")),
        ("a/Cargo.toml", Some("a")),
        ("a/b/Cargo.toml", Some("a/b")),
        (".cargo/config.toml", Some(".")),
        (".cargo/config", Some(".")),
        ("a/.cargo/config.toml", Some("a")),
        ("a/.cargo/config", Some("a")),
        ("a/lib.rs", None),
        ("a/NotCargo.toml", None),
        ("xCargo.toml", None),
    ] {
        assert_eq!(manifest_folder(file).as_deref(), expected, "{file}");
    }
}
