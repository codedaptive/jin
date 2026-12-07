use crate::manifest_file::MANIFEST_FILE;

#[test]
fn manifest_file_is_cargo_toml() {
    assert_eq!(MANIFEST_FILE, "Cargo.toml");
}
