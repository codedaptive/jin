#[test]
fn yarn_runs_vitest_and_reruns_only_the_failure() {
    if !super::available::available(&["yarn", "node", "vitest"]) { return; }
    super::vitest_project::exercise(&["yarn", "run", "vitest", "run", "--globals"]);
}
