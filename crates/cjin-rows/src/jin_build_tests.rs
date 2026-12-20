// codechi:test zut
use super::jin_build;

#[test]
fn jin_build_names_the_release_else_the_digest_else_unread() {
    for (what, version, release, digest, expected) in [
        ("release", "2.0.15", Some("fb7aba6502bc"), None, "cjin 2.0.15 (fb7aba6502bc)"),
        ("digest", "2.0.15", None, Some("exe-0123456789abcdef01234567"), "cjin 2.0.15 (exe-0123456789abcdef01234567)"),
        ("neither", "2.0.15", None, None, "cjin 2.0.15 (unread)"),
        ("release wins", "2.0.15", Some("fb7aba6502bc"), Some("exe-0123456789abcdef01234567"), "cjin 2.0.15 (fb7aba6502bc)"),
    ] {
        assert_eq!(jin_build(version, release, digest), expected, "{what}");
    }
}
