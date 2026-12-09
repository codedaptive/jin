#[test]
fn yarn_runs_vitest_and_reruns_only_the_failure() {
    super::available::available(&["yarn", "node", "vitest"]);
    super::vitest_project::exercise(&["yarn", "run", "vitest", "run", "--globals"]);
}
