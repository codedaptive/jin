// codechi:test zut
use crate::folders_between;

#[test]
fn folders_between_walks_from_root_to_file() {
    let mut failures = Vec::new();
    for (root, file, expected) in [
        ("", "a/b.rs", vec!["", "a", "a/b.rs"]),
        ("crates/x", "crates/x/f.rs", vec!["crates/x", "crates/x/f.rs"]),
        (
            "crates/x",
            "crates/x/src/a/b.rs",
            vec!["crates/x", "crates/x/src", "crates/x/src/a", "crates/x/src/a/b.rs"],
        ),
        ("crates/x", "crates/x", vec!["crates/x"]),
        ("crates/x", "other/y.rs", vec!["crates/x", "crates/x/other", "crates/x/other/y.rs"]),
    ] {
        let actual = folders_between(root, file);
        if actual != expected {
            failures.push(format!("root {root:?}, file {file:?}: got {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
