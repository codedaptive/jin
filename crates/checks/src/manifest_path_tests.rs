use crate::manifest_path::manifest_path;

#[test]
fn manifest_path_is_the_folders_cargo_toml() {
    let rows = [(".", "Cargo.toml"), ("crates", "crates/Cargo.toml"), ("crates/app", "crates/app/Cargo.toml")];
    let failures: Vec<String> = rows
        .iter()
        .filter(|(folder, want)| manifest_path(folder) != *want)
        .map(|(folder, want)| format!("{folder:?}: want {want:?}, got {:?}", manifest_path(folder)))
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
