use super::key_or_named;
use crate::scratch::{absent, Scratch};
use std::path::Path;

#[test]
fn key_or_named_preserves_the_unresolved_suffix() {
    let scratch = Scratch::linked("key-or-named");
    for (name, input, expected, unresolved) in [
        (
            "resolved",
            scratch.root().join("link/file"),
            scratch.root().join("dir/file"),
            false,
        ),
        (
            "missing under link",
            scratch.root().join("link/gone/child"),
            scratch.root().join("dir/gone/child"),
            false,
        ),
        (
            "loop",
            scratch.root().join("loop/child"),
            scratch.root().join("loop/child"),
            true,
        ),
        (
            "missing from root",
            Path::new("/jin-key-or-named-absent/child").to_path_buf(),
            Path::new("/jin-key-or-named-absent/child").to_path_buf(),
            false,
        ),
    ] {
        let actual = key_or_named(&input, absent);
        assert_eq!(actual, (expected, unresolved), "{name}");
    }
}
