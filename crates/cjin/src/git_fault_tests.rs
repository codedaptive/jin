use super::git_fault::git_fault;

#[test]
fn a_git_error_is_the_git_fault_and_a_stop_stays_a_stop() {
    let stopped = cjin_runner::told_to_stop("git ls-files");
    for (error, expected) in [
        ("git ls-files: fatal: bad".to_string(),
         "4:git ls-files: fatal: bad\ntool fault: git; slower path: the same command once git answers".to_string()),
        ("4:git status: fatal: bad".to_string(),
         "4:git status: fatal: bad\ntool fault: git; slower path: the same command once git answers".to_string()),
        (stopped.clone(), stopped.clone()),
        (format!("4:{stopped}"), format!("4:{stopped}")),
    ] {
        assert_eq!(git_fault(error.clone()), expected, "{error}");
    }
}
