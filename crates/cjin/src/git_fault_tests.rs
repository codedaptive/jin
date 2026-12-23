use super::git_fault::git_fault;

#[test]
fn a_git_error_is_the_git_fault_and_a_stop_or_a_bound_cut_stays_as_it_is() {
    let stopped = cjin_runner::told_to_stop("git ls-files");
    let bound = "git rev-parse --verify --end-of-options HEAD^{commit} was stopped at the bound --within gave this invocation.";
    for (error, expected) in [
        (bound.to_string(), bound.to_string()),
        (format!("4:git rev-parse --verify --end-of-options {bound}^{{commit}}: exited with 128"),
         format!("4:git rev-parse --verify --end-of-options {bound}^{{commit}}: exited with 128\ntool fault: git; slower path: the same command once git answers")),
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
