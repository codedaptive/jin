// codechi:test zut
use super::help::USAGE;
use super::version_text::version_text;

#[test]
fn version_text_is_the_build_line_then_the_usage_when_asked() {
    let release = Some("4f2a9c1e0b3d");
    let digest = Some("exe-0123456789abcdef01234567");
    for (what, release, digest, with_usage, expected) in [
        ("release", release, digest, false, "cjin 2.0.15 (4f2a9c1e0b3d)\n".to_string()),
        ("local", None, digest, false, "cjin 2.0.15 (exe-0123456789abcdef01234567)\n".to_string()),
        ("unread", None, None, false, "cjin 2.0.15 (unread)\n".to_string()),
        ("invalid release", Some("dev"), None, false, "cjin 2.0.15 (unread)\n".to_string()),
        ("help", release, None, true, format!("cjin 2.0.15 (4f2a9c1e0b3d)\n{USAGE}\n")),
    ] {
        assert_eq!(version_text("2.0.15", release, digest, with_usage), expected, "{what}");
    }
}
