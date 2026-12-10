use receipts::{Outcome, Verdict};

use super::{build_errors, ran_no_tests, BROKEN_PHRASES};
use crate::broken::find_broken;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// The outcome of a vitest check's finished run, from its log, read line by line, its exit code and its test
/// `entries` (`read_tests`) (spec s9, s10). The first that
/// applies: a line with one of vitest's broken phrases, a full-disk line (`find_broken`'s) or the check's `broken_when`
/// is `broken`, that line the reason; a run killed by a signal (`exit_code` None) is `broken`; a test file that failed
/// to load or a vitest that failed to start (`build_errors`) is `failed` whatever the exit code, whether or not tests
/// also failed (spec s10 duty 5); a failed test is `failed` whatever the exit code; an exit code other than 0 is
/// `failed`, except a run in which no test ran and vitest's own guard printed `No test files found`, which it ends with
/// exit 1; a run in which no test ran is `no tests` (spec s20 item 8: a run of only skipped tests is one); anything
/// else is `proven`. The reason: `broken` gives its line (or the signal), a failed build `the build failed: ` and its
/// first errors joined by `; ` on one line, anything else is empty. The outcome carries `exit_code` as given. `hung` is
/// decided by `run_check`, which knows it stopped the run; `not available` by `run_check` for a tool missing before the
/// run, and by `read_exited` (`cannot_execute`) for an exited run naming a program outside the repository. This reads
/// only a run that ended, and `read_exited` then lets `cannot_execute` replace a non-zero exit's outcome for exit 126
/// or 127, or cargo's could-not-execute line, unless a broken phrase broke the run.
pub fn vitest_verdict(
    log: &RunLog<'_>,
    exit_code: Option<i32>,
    broken_when: &[String],
    entries: &[TestEntry],
) -> Outcome {
    let outcome = |verdict, reason: String| Outcome { verdict, reason, exit_code };
    if let Some(reason) = find_broken(log.plain_lines(), BROKEN_PHRASES, broken_when) {
        return outcome(Verdict::Broken, reason);
    }
    let Some(code) = exit_code else {
        return outcome(Verdict::Broken, "the run was killed by a signal".to_string());
    };
    if let Some(errors) = build_errors(log) {
        return outcome(Verdict::Failed, format!("the build failed: {}", errors.join("; ")));
    }
    if entries.iter().any(|entry| entry.outcome == TestOutcome::Failed) {
        return outcome(Verdict::Failed, String::new());
    }
    let no_tests = ran_no_tests(log, entries);
    if code != 0 && !(no_tests && found_no_test_files(log)) {
        return outcome(Verdict::Failed, String::new());
    }
    outcome(if no_tests { Verdict::NoTests } else { Verdict::Proven }, String::new())
}

/// vitest's line for a run that found no test file to run.
fn found_no_test_files(log: &RunLog<'_>) -> bool {
    log.plain_lines().any(|line| line.contains("No test files found"))
}
