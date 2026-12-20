// codechi:test zut
use super::same_build;

#[test]
fn same_build_only_when_both_are_present_and_equal() {
    for (what, recorded, running, expected) in [
        ("equal", Some("cjin 2.0.15 (exe-0123)"), Some("cjin 2.0.15 (exe-0123)"), true),
        ("different builds", Some("cjin 2.0.15 (exe-0123)"), Some("cjin 2.0.15 (exe-4567)"), false),
        ("another version", Some("cjin 2.0.14 (4f2a9c1)"), Some("cjin 2.0.15 (4f2a9c1)"), false),
        ("no record", None, Some("cjin 2.0.15 (exe-0123)"), false),
        ("no running build", Some("cjin 2.0.15 (exe-0123)"), None, false),
        ("both absent", None, None, false),
        ("stored unread line, no running build", Some("cjin 2.0.15 (unread)"), None, false),
    ] {
        assert_eq!(same_build(recorded, running), expected, "{what}");
    }
}
