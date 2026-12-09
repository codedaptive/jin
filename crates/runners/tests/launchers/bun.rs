#[test]
fn bun_runs_vitest_and_reruns_only_the_failure() {
    super::available::available(&["bun", "node", "vitest"]);
    super::vitest_project::exercise(&["bun", "x", "--no-install", "vitest", "run", "--globals"]);
}
