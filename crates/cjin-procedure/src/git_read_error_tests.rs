// codechi:test zut
use crate::git_read_error::git_read_error;

#[test]
fn prefixes_only_non_stop_errors() {
    for (code, error, expected) in [
        ("4", "git status: failed".into(), "4:git status: failed"),
        ("4", "git status was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.".into(),
            "git status was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none."),
        ("4", cjin_runner::told_to_stop("git cat-file --batch"),
            "git cat-file --batch was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."),
    ] {
        assert_eq!(git_read_error(code, error), expected, "{expected}");
    }
}
