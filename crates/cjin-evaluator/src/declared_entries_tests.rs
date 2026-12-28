use super::declared_entries;
use std::path::{Path, PathBuf};

#[test]
fn declared_entries_are_joined_to_the_top_and_folded() {
    let cases = [
        ("relative", "ext/f", "/top/ext/f"),
        ("parent folded", "a/../b", "/top/b"),
        ("current folded", "./x", "/top/x"),
        ("above the top", "../ext/f", "/ext/f"),
        ("absolute", "/ext/f", "/ext/f"),
    ];
    for (label, entry, expected) in cases {
        assert_eq!(declared_entries(Path::new("/top"), &[entry.into()]), [PathBuf::from(expected)], "{label}");
    }
}
