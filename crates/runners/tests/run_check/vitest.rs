// These zone tests run only what works offline. Vitest need not be installed here, and its package runners could
// download it, so no test starts vitest. A check running `sh -c` prints vitest-format output instead; the
// not-available case uses vitest absent from PATH. Each test returns early when node is not on PATH (the runner
// needs it, so the verdict would name node), and the not-available case also when vitest is on PATH.

use super::support::{check, TempDir};
use checks::Kind;
use receipts::Verdict;
use runners::TestOutcome;
use std::fs;

#[test]
fn verbose_each_rows_are_separate_passing_entries() {
    // The runner requires node even though this fixture is printed by sh.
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
    let result = dir.run(&check(Kind::Test, Some("vitest"), &["sh", "-c", "cat vitest-out.txt"]));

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
    // The runner requires node even though this fixture is printed by sh.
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
    let result = dir.run(&check(Kind::Test, Some("vitest"), &["sh", "-c", "cat vitest-out.txt; exit 1"]));

    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert!(result.entries.iter().any(|entry| {
        entry.name == "src/sum.test.ts > sum > adds 2 + 2 = 5" && entry.outcome == TestOutcome::Failed
    }));
}

#[test]
fn absent_vitest_program_is_not_available() {
    // Never start vitest, and isolate its absence from the runner's node requirement.
    if procio::which("vitest").is_some() || procio::which("node").is_none() {
        return;
    }
    let dir = TempDir::new();
    let result = dir.run(&check(Kind::Test, Some("vitest"), &["vitest", "run"]));

    assert_eq!(result.outcome.verdict, Verdict::NotAvailable, "{}", result.outcome.reason);
    assert!(result.outcome.reason.contains("vitest"), "{}", result.outcome.reason);
}
