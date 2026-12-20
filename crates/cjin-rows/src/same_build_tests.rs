// codechi:test zut
use super::same_build;

#[test]
fn same_build_only_for_the_same_readable_build() {
    for (what, recorded, running, expected) in [
        ("same", Some("cjin 2.0.15 (exe-0123)"), "cjin 2.0.15 (exe-0123)", true),
        ("same release", Some("cjin 2.0.15 (4f2a9c1)"), "cjin 2.0.15 (4f2a9c1)", true),
        ("another build", Some("cjin 2.0.15 (exe-0123)"), "cjin 2.0.15 (exe-4567)", false),
        ("another version", Some("cjin 2.0.14 (4f2a9c1)"), "cjin 2.0.15 (4f2a9c1)", false),
        ("no record", None, "cjin 2.0.15 (exe-0123)", false),
        ("unread", Some("cjin 2.0.15 (unread)"), "cjin 2.0.15 (unread)", false),
    ] {
        assert_eq!(same_build(recorded, running), expected, "{what}");
    }
}
