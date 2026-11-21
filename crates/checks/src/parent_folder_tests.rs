use crate::parent_folder::parent_folder;

#[test]
fn parent_folder_is_the_part_before_the_last_slash_or_the_top() {
    let rows = [
        ("tensile.toml", "."),
        ("crates", "."),
        ("crates/app", "crates"),
        ("crates/app/tests/tensile.toml", "crates/app/tests"),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter(|(path, want)| parent_folder(path) != *want)
        .map(|(path, want)| format!("{path:?}: want {want:?}, got {:?}", parent_folder(path)))
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
