use std::path::Path;

use super::same_folder::same_folder;

#[test]
fn same_folder_ignores_case_and_nothing_else() {
    let rows = [
        ("equal", "/a/b", "/a/b", true),
        ("case differs", "/a/B", "/a/b", true),
        ("an ancestor", "/a", "/a/b", false),
        ("a sibling with a common prefix", "/a/bc", "/a/b", false),
        ("non-ASCII case", "/a/Ä", "/a/ä", true),
    ];
    for (name, a, b, expected) in rows {
        assert_eq!(same_folder(Path::new(a), Path::new(b)), expected, "row {name}");
    }
}
