use crate::folder_file::folder_file;

#[test]
fn folder_file_joins_the_folder_and_the_name_with_the_top_as_dot() {
    let rows = [
        (".", "Cargo.toml", "Cargo.toml"),
        (".", "crates", "crates"),
        ("crates", "app", "crates/app"),
        ("crates/app", "Cargo.toml", "crates/app/Cargo.toml"),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter(|(folder, name, want)| folder_file(folder, name) != *want)
        .map(|(folder, name, want)| format!("{folder:?} {name:?}: want {want:?}, got {:?}", folder_file(folder, name)))
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
