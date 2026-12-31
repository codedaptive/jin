// codechi:test zut
use super::version_text::version_text;
use super::help::USAGE;

#[test]
fn version_text_is_the_build_line_then_the_usage_when_asked() {
    for (what, build, with_usage, expected) in [
        ("release", "cjin 2.0.15 (4f2a9c1)", false, "cjin 2.0.15 (4f2a9c1)\n".to_string()),
        ("local", "cjin 2.0.15 (exe-0123456789abcdef01234567)", false, "cjin 2.0.15 (exe-0123456789abcdef01234567)\n".to_string()),
        ("unread", "cjin 2.0.15 (unread)", false, "cjin 2.0.15 (unread)\n".to_string()),
        ("help", "cjin 2.0.15 (4f2a9c1)", true, format!("cjin 2.0.15 (4f2a9c1)\n{USAGE}\n")),
    ] {
        assert_eq!(version_text(build, with_usage), expected, "{what}");
    }
}
