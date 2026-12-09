#[test]
fn pdm_runs_pytest_and_reruns_only_the_failure() {
    super::available::available(&["pdm", "pytest"]);
    super::pytest_project::exercise(&["pdm", "run", "pytest", "-v", "-p", "no:cacheprovider"]);
}
