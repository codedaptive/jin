use crate::path_from_folder;

#[test]
fn path_from_folder_cases() {
    let rows = [
        ("jin.toml", "", "jin.toml"),
        ("jin.toml", "sub", "../jin.toml"),
        ("sub/jin.toml", "sub", "jin.toml"),
        ("validation/jin", "a/b", "../../validation/jin"),
        ("sub/a/x", "sub/b", "../a/x"),
        ("sub", "sub", "."),
        ("sub", "sub/x", ".."),
        ("subway/x", "sub", "../subway/x"),
    ];
    for (path, folder, want) in rows {
        assert_eq!(path_from_folder(path, folder), want, "row: ({path:?}, {folder:?})");
    }
}
