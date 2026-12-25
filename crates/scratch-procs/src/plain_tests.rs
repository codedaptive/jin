use std::path::Path;

use crate::plain::plain;

#[test]
fn accepts_only_absolute_paths_without_dot_parts() {
    let rows: [(&str, &str, bool); 6] = [
        ("absolute two parts", "/a/b", true),
        ("root", "/", true),
        ("relative", "a/b", false),
        ("leading dot", "./a", false),
        ("parent in middle", "/a/../b", false),
        ("trailing parent", "/a/b/..", false),
    ];
    for (label, path, expected) in rows {
        assert_eq!(plain(Path::new(path)), expected, "{label}: {path}");
    }
}
