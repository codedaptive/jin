#[test]
fn poetry_runs_pytest_and_reruns_only_the_failure() {
    if !super::available::available(&["poetry", "pytest"]) { return; }
    super::pytest_project::exercise(&["poetry", "run", "pytest", "-v", "-p", "no:cacheprovider"]);
}
