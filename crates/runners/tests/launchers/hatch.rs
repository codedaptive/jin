#[test]
fn hatch_runs_pytest_and_reruns_only_the_failure() {
    if !super::available::available(&["hatch", "pytest"]) { return; }
    super::pytest_project::exercise(&["hatch", "run", "pytest", "-v", "-p", "no:cacheprovider"]);
}
