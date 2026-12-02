// The shell fixtures check verbose rows and a named default-reporter failure. The missing-program case gives the
// check a PATH with node but no vitest. The real-run cases start the global vitest offline with --globals, checking
// passing and failing entries; their home, temp and caches point to scratch removed with the throwaway project,
// which carries its own package.json so vitest's module cache stays in its node_modules.
// All cases return early if node is absent; the real runs also return early if vitest is absent.

use super::support::{check, shell, TempDir};
use checks::Kind;
use receipts::Verdict;
use runners::TestOutcome;
use std::fs;

#[test]
fn verbose_each_rows_are_separate_passing_entries() {
    // The runner requires node even though this fixture is printed by the shell.
    if procio::which("node").is_none() {
        return;
    }
    let dir = TempDir::new();
    fs::write(dir.path("vitest-out.txt"), "\n ✓ src/sum.test.ts > sum > adds 1 + 2 = 3 1ms
 ✓ src/sum.test.ts > sum > adds 2 + 2 = 4 1ms
 ✓ src/sum.test.ts > sum > adds 3 + 2 = 5 1ms

 Test Files  1 passed (1)
      Tests  3 passed (3)
").unwrap();
    let result = dir.run(&check(Kind::Test, Some("vitest"), &shell("cat vitest-out.txt", "type vitest-out.txt")));

    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    let mut names: Vec<_> = result.entries.iter().map(|entry| entry.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, vec![
        "src/sum.test.ts > sum > adds 1 + 2 = 3",
        "src/sum.test.ts > sum > adds 2 + 2 = 4",
        "src/sum.test.ts > sum > adds 3 + 2 = 5",
    ]);
    assert!(result.entries.iter().all(|entry| entry.outcome == TestOutcome::Passed));
}

#[test]
fn default_reporter_failure_has_named_failed_entry() {
    // The runner requires node even though this fixture is printed by the shell.
    if procio::which("node").is_none() {
        return;
    }
    let dir = TempDir::new();
    fs::write(dir.path("vitest-out.txt"), "\n ❯ src/sum.test.ts (3 tests | 1 failed) 12ms
     × adds 2 + 2 = 5 4ms

⎯⎯⎯⎯⎯⎯⎯ Failed Tests 1 ⎯⎯⎯⎯⎯⎯⎯

 FAIL  src/sum.test.ts > sum > adds 2 + 2 = 5
AssertionError: expected 4 to be 5 // Object.is equality
 ❯ src/sum.test.ts:6:20

⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯⎯[1/1]⎯

 Test Files  1 failed (1)
      Tests  1 failed | 2 passed (3)
").unwrap();
    let result = dir.run(&check(Kind::Test, Some("vitest"), &shell("cat vitest-out.txt; exit 1", "type vitest-out.txt & exit 1")));

    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert!(result.entries.iter().any(|entry| {
        entry.name == "src/sum.test.ts > sum > adds 2 + 2 = 5" && entry.outcome == TestOutcome::Failed
    }));
}

#[test]
fn absent_vitest_program_is_not_available() {
    let Some(node) = procio::which("node") else {
        return;
    };
    let dir = TempDir::new();
    fs::create_dir(dir.outside("bin")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(node, dir.outside("bin/node")).unwrap();
    // Off Unix a `node.cmd` that starts node: a test cannot assume the privilege Windows needs to create a symlink.
    #[cfg(windows)]
    super::support::script(&dir.outside("bin/node"), "", &format!("\"{}\" %*\r\n", node.display()));
    let mut check = check(Kind::Test, Some("vitest"), &["vitest", "run"]);
    check.env.insert("PATH".into(), dir.outside("bin").to_str().unwrap().into());
    let result = dir.run(&check);

    assert_eq!(result.outcome.verdict, Verdict::NotAvailable, "{}", result.outcome.reason);
    assert!(result.outcome.reason.contains("vitest"), "{}", result.outcome.reason);
}

fn scratch_env(dir: &TempDir) -> std::collections::BTreeMap<String, String> {
    [
        ("HOME", "home"),
        ("TMPDIR", "tmp"),
        ("XDG_CONFIG_HOME", "config"),
        ("XDG_CACHE_HOME", "cache"),
        ("XDG_DATA_HOME", "data"),
        ("XDG_STATE_HOME", "state"),
        ("npm_config_cache", "npm-cache"),
        ("NODE_COMPILE_CACHE", "node-cache"),
    ]
    .into_iter()
    .map(|(name, folder)| {
        let path = dir.outside(folder);
        fs::create_dir(&path).unwrap();
        (name.into(), path.to_str().unwrap().into())
    })
    .collect()
}

fn real_vitest(failing: bool) {
    // The real runs need both the global offline vitest and node on the inherited PATH.
    if procio::which("vitest").is_none() || procio::which("node").is_none() {
        return;
    }
    let dir = TempDir::new();
    // vitest keeps its caches in `node_modules` at the nearest package root above the project, so the project is
    // a package of its own: without it they land in any package folder above (a home folder's, for one).
    fs::write(dir.path("package.json"), "{ \"private\": true }\n").unwrap();
    fs::write(dir.path(".gitignore"), "node_modules/\n").unwrap();
    let expected = if failing { 5 } else { 4 };
    fs::write(dir.path("sum.test.js"), format!(r#"
        describe('sum', () => {{
            it('adds one and two', () => expect(1 + 2).toBe(3));
            it.each([[2, 2, {expected}], [3, 2, 5]])('adds %i and %i to %i', (a, b, result) => {{
                expect(a + b).toBe(result);
            }});
        }});
    "#)).unwrap();
    let mut check = check(Kind::Test, Some("vitest"), &["vitest", "run", "--globals"]);
    check.env = scratch_env(&dir);
    let result = dir.run(&check);
    let log = fs::read_to_string(dir.outside("output.log")).unwrap();
    eprintln!("vitest output:\n{log}");
    assert_eq!(result.outcome.verdict, if failing { Verdict::Failed } else { Verdict::Proven },
        "{}\n{log}", result.outcome.reason);
    let mut entries: Vec<_> = result.entries.iter().map(|entry| (entry.name.as_str(), entry.outcome)).collect();
    entries.sort_unstable_by_key(|entry| entry.0);
    let row_name = if failing { "sum.test.js > sum > adds 2 and 2 to 5" } else { "sum.test.js > sum > adds 2 and 2 to 4" };
    assert_eq!(entries, vec![
        (row_name, if failing { TestOutcome::Failed } else { TestOutcome::Passed }),
        ("sum.test.js > sum > adds 3 and 2 to 5", TestOutcome::Passed),
        ("sum.test.js > sum > adds one and two", TestOutcome::Passed),
    ], "{log}");
}

#[test]
fn real_vitest_passing_entries() {
    real_vitest(false);
}

#[test]
fn real_vitest_failing_entry() {
    real_vitest(true);
}
