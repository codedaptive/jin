#[test]
fn pdm_runs_pytest_and_reruns_only_the_failure() {
    if !super::available::available(&["pdm", "pytest"]) { return; }
    super::pytest_project::exercise(&["pdm", "run", "pytest", "-v", "-p", "no:cacheprovider"]);
}
