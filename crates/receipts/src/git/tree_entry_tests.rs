use super::TreeEntry;

fn entry(mode: &str, oid: &str, path: &str) -> TreeEntry {
    TreeEntry { mode: mode.into(), oid: oid.into(), path: path.into() }
}

#[test]
fn fields_hold_what_was_given() {
    let e = entry("100755", "0123456789abcdef0123456789abcdef01234567", "bin/run");
    assert_eq!(e.mode, "100755");
    assert_eq!(e.oid, "0123456789abcdef0123456789abcdef01234567");
    assert_eq!(e.path, "bin/run");
}

#[test]
fn equal_only_when_every_field_is_equal() {
    let a = entry("100644", "aa", "src/a.rs");
    assert_eq!(a.clone(), entry("100644", "aa", "src/a.rs"));
    assert_ne!(a, entry("100755", "aa", "src/a.rs"));
    assert_ne!(a, entry("100644", "bb", "src/a.rs"));
    assert_ne!(a, entry("100644", "aa", "src/b.rs"));
}
