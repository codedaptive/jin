use std::path::{Path, PathBuf};

use crate::trace::macos::resolve_read::resolve_read;

#[test]
fn resolve_read_joins_a_relative_path_to_its_base() {
    for (name, base, path, expected) in [
        ("empty base keeps the path", "", "/etc/hosts", "/etc/hosts"),
        ("relative path under the base", "/w", "a.txt", "/w/a.txt"),
        ("interior dots go", "/w", "./a/./b", "/w/a/b"),
        ("doubled separators go", "/w/", "x//y", "/w/x/y"),
        ("parent steps are kept", "/w/sub", "../a", "/w/sub/../a"),
        ("an absolute path ignores the base", "/w", "/abs/f", "/abs/f"),
    ] {
        assert_eq!(resolve_read(Path::new(base), Path::new(path)), PathBuf::from(expected), "{name}");
    }
}
