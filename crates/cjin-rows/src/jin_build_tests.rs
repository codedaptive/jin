// codechi:test zut
use super::jin_build;

#[test]
fn jin_build_names_the_release_else_the_digest_else_none() {
    for (what, version, release, digest, expected) in [
        ("release", "2.0.15", Some("fb7aba6502bc"), None, Some("cjin 2.0.15 (fb7aba6502bc)")),
        ("digest", "2.0.15", None, Some("exe-0123456789abcdef01234567"), Some("cjin 2.0.15 (exe-0123456789abcdef01234567)")),
        ("neither", "2.0.15", None, None, None),
        ("release unread", "2.0.15", Some("unread"), None, None),
        ("digest unread", "2.0.15", None, Some("unread"), None),
        ("bad release falls to digest", "2.0.15", Some("unread"), Some("exe-0123456789abcdef01234567"), Some("cjin 2.0.15 (exe-0123456789abcdef01234567)")),
        ("release wins", "2.0.15", Some("fb7aba6502bc"), Some("exe-0123456789abcdef01234567"), Some("cjin 2.0.15 (fb7aba6502bc)")),
    ] {
        assert_eq!(jin_build(version, release, digest).as_deref(), expected, "{what}");
    }
}
