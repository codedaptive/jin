// codechi:test zut
use super::build_line;

#[test]
fn build_line_names_the_release_build_else_the_executable_else_unread() {
    for (what, env_build, exe, expected) in [
        ("release", Some("4f2a9c1"), Some("exe-0123"), "cjin 2.0.15 (4f2a9c1)"),
        ("local", None, Some("exe-0123"), "cjin 2.0.15 (exe-0123)"),
        ("unread", None, None, "cjin 2.0.15 (unread)"),
    ] {
        assert_eq!(build_line("2.0.15", env_build, exe.map(str::to_string)), expected, "{what}");
    }
}
