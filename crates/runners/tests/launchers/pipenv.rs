#[test]
fn pipenv_runs_pytest_and_reruns_only_the_failure() {
    super::available::available(&["pipenv", "pytest"]);
    super::pytest_project::exercise(&["pipenv", "run", "--system", "pytest", "-v", "-p", "no:cacheprovider"]);
}
