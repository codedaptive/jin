use super::base_error;
use crate::prove::bound_cut::bound_cut;

#[test]
fn cut_at_deadline() {
    let stop = cjin_runner::told_to_stop("git rev-parse");
    let git = "4:git rev-parse: failed\ntool fault: git; slower path: the same command once git answers";
    for (error, past, expected) in [
        (git, true, "4:git rev-parse: failed\ntool fault: no-progress; slower path: a longer --within, or none"),
        (git, false, git),
        (stop.as_str(), true, stop.as_str()),
    ] {
        assert_eq!(bound_cut(error.into(), past), expected, "{error} past={past}");
    }
}

#[test]
fn only_missing_upstream_uses_head() {
    let stop = cjin_runner::told_to_stop("git rev-parse");
    for (error, upstream, expected) in [
        ("git rev-parse: fatal: no upstream configured for branch 'main'", None, Ok("HEAD")),
        (stop.as_str(), None, Err(stop.as_str())),
        ("git rev-parse: failed", None, Err("tool fault: git; slower path: the same command once git answers")),
        ("git merge-base HEAD @{upstream}: ", Some("origin/main"), Err("tool fault: git; slower path: the same command with --base <revision>")),
    ] {
        let answer = base_error(error.into(), upstream);
        match expected {
            Ok(base) => assert_eq!(answer.unwrap(), base, "{error}"),
            Err(token) => assert!(answer.unwrap_err().ends_with(token), "{error}"),
        }
    }
}
