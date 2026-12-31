// codechi:test zut
use super::same_manifest;

#[test]
fn same_manifest_never_matches_a_never_equal_state() {
    let cases = [
        ("h", "h", true),
        ("h", "g", false),
        ("unreadable:", "unreadable:", false),
        ("unchecked", "unchecked", false),
        ("", "", true),
    ];
    let failed: Vec<_> = cases.into_iter().filter(|(kept, now, want)| same_manifest(kept, now) != *want).collect();
    assert!(failed.is_empty(), "{failed:?}");
}
