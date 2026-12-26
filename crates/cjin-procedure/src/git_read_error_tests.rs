// codechi:test zut
use crate::git_read_error::git_read_error;
use cjin_runner::{RunFault, StopKind};

#[test]
fn prefixes_only_non_stop_errors() {
    let failed = |text: &str| RunFault::Failed(text.to_owned());
    let stopped = |kind: StopKind, text: &str| RunFault::Stopped(kind, text.to_owned());
    let told = "git cat-file --batch was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let bound = "git status was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    for (code, error, expected) in [
        ("4", failed("git status: failed"), failed("4:git status: failed")),
        ("3", failed("git ls-tree: failed"), failed("3:git ls-tree: failed")),
        ("4", stopped(StopKind::Ended, told), stopped(StopKind::Ended, told)),
        ("4", stopped(StopKind::Refused, told), stopped(StopKind::Refused, told)),
        ("4", stopped(StopKind::Bound, bound), stopped(StopKind::Bound, bound)),
        ("4", failed("4:git missing"), failed("4:git missing")),
        ("3", failed("4:git missing"), failed("4:git missing")),
        ("4", failed("1:git status: failed"), failed("4:1:git status: failed")),
    ] {
        assert_eq!(git_read_error(code, error), expected, "{expected:?}");
    }
}
