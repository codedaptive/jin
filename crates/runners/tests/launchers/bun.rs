#[test]
fn bun_runs_vitest_and_reruns_only_the_failure() {
    if !super::available::available(&["bun", "node", "vitest"]) { return; }
    super::vitest_project::exercise(&["bun", "x", "--no-install", "vitest", "run", "--globals"]);
}
