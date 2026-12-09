#[test]
fn poetry_runs_pytest_and_reruns_only_the_failure() {
    super::available::available(&["poetry", "pytest"]);
    super::pytest_project::exercise(&["poetry", "run", "pytest", "-v", "-p", "no:cacheprovider"]);
}
