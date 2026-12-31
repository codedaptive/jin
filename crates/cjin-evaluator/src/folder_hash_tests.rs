// codechi:test zut
use super::folder_hash;

#[test]
fn directory_and_names_hashes_mark_folders() {
    for (hash, expected) in [
        ("d", true),
        ("names:0123", true),
        ("-", false),
        ("f", false),
        ("unreadable:", false),
        ("e69de29bb2d1d6434b8b29ae775ad8c2e48c5391", false),
        ("unreadable:names:x", true),
        ("unreadable:names:", true),
    ] {
        assert_eq!(folder_hash(hash), expected, "{hash}");
    }
}
