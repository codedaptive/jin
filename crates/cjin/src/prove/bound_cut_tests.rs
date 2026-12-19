use super::base_error;
use crate::prove::bound_cut::bound_cut;

#[test]
fn cut_at_deadline() {
    let stop = cjin_runner::told_to_stop("git rev-parse");
    let git = "4:git rev-parse: failed\ntool fault: git; slower path: the same command once git answers";
    for (error, past, launched, expected) in [
        (git, true, false, Err("4:git rev-parse: failed\ntool fault: git; slower path: the same command once git answers\ntool fault: no-progress; slower path: a longer --within, or none")),
        (git, false, true, Err(git)),
        (stop.as_str(), true, true, Err("git rev-parse was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.")),
        (git, true, true, Ok("git rev-parse: failed\ntool fault: git; slower path: the same command once git answers")),
    ] {
        let result = bound_cut(error.into(), past, launched);
        assert_eq!(result.as_deref().map_err(String::as_str), expected, "{error} past={past} launched={launched}");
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
