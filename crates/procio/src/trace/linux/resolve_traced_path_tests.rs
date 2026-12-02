use std::path::{Path, PathBuf};

use crate::trace::linux::resolve_traced_path::resolve_traced_path;

#[test]
fn resolve_traced_path_makes_the_named_path_absolute() {
    let cases = [
        ("absolute kept", "/etc/hosts", Some("/work"), false, Some("/etc/hosts")),
        ("absolute with no base", "/etc/hosts", None, false, Some("/etc/hosts")),
        ("dot and repeated separators dropped", "/a//./b/", None, false, Some("/a/b")),
        ("dot-dot kept", "/a/../b", None, false, Some("/a/../b")),
        ("relative joined", "src/main.rs", Some("/work"), false, Some("/work/src/main.rs")),
        ("relative dot joined", "./a", Some("/work"), false, Some("/work/a")),
        ("relative dot-dot kept", "../a", Some("/work/x"), false, Some("/work/x/../a")),
        ("relative with no base", "a", None, false, None),
        ("relative on a base with no root", "a", Some("socket:[123]"), false, None),
        ("empty is the base", "", Some("/work/dir"), true, Some("/work/dir")),
        ("empty without the flag", "", Some("/work"), false, None),
        ("empty with a base with no root", "", Some("pipe:[7]"), true, None),
    ];
    for (name, path, base, empty_is_base, expected) in cases {
        assert_eq!(
            resolve_traced_path(Path::new(path), base.map(Path::new), empty_is_base),
            expected.map(PathBuf::from),
            "{name}"
        );
    }
}
