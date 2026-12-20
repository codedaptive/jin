// codechi:test zut
use super::is_build_id;

#[test]
fn is_build_id_accepts_a_release_commit_or_an_exe_digest() {
    for (id, expected) in [
        ("fb7aba6502bc", true),
        ("exe-0123456789abcdef01234567", true),
        ("unread", false),
        ("", false),
        ("fb7aba6502b", false),
        ("fb7aba6502bcd", false),
        ("FB7ABA6502BC", false),
        ("exe-0123456789abcdef0123456", false),
        ("exe-0123456789abcdef012345678", false),
        ("fb7aba6502bg", false),
    ] {
        assert_eq!(is_build_id(id), expected, "{id:?}");
    }
}
