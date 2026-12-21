// codechi:test zut
use super::same_build;

#[test]
fn same_build_only_when_both_are_present_and_equal() {
    let digest = Some("cjin 2.0.15 (exe-0123456789abcdef01234567)");
    let unread = Some("cjin 2.0.15 (unread)");
    let short = Some("cjin 2.0.15 (exe-0123)");
    for (what, recorded, running, expected) in [
        ("equal", digest, digest, true),
        ("different builds", digest, Some("cjin 2.0.15 (exe-0123456789abcdef01234568)"), false),
        ("another version", Some("cjin 2.0.14 (4f2a9c123456)"), Some("cjin 2.0.15 (4f2a9c123456)"), false),
        ("no record", None, digest, false),
        ("no running build", digest, None, false),
        ("both absent", None, None, false),
        ("stored unread line, no running build", unread, None, false),
        ("both unread", unread, unread, false),
        ("both an unreadable id", short, short, false),
    ] {
        assert_eq!(same_build(recorded, running), expected, "{what}");
    }
}
