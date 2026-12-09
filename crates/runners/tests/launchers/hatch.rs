#[test]
fn hatch_runs_pytest_and_reruns_only_the_failure() {
    super::available::available(&["hatch", "pytest"]);
    super::pytest_project::exercise(&["hatch", "run", "pytest", "-v", "-p", "no:cacheprovider"]);
}
