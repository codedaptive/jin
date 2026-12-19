// codechi:test zut
use crate::git_read_error::git_read_error;

#[test]
fn prefixes_only_non_stop_errors() {
    for (code, error, expected) in [
        ("4", "git status: failed".into(), "4:git status: failed"),
        ("4", "4:git status: failed".into(), "4:git status: failed"),
        ("4", "1:git ls-files: failed".into(), "4:1:git ls-files: failed"),
        ("3", "git ls-tree: failed".into(), "3:git ls-tree: failed"),
        ("4", cjin_runner::told_to_stop("git cat-file --batch"),
            "git cat-file --batch was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."),
    ] {
        assert_eq!(git_read_error(code, error), expected, "{expected}");
    }
}
