use receipts::{Outcome, Verdict};

use super::{build_errors, ran_no_tests, read_tests, BROKEN_PHRASES};
use crate::broken::find_broken;
use crate::text::strip_colour;
use crate::TestOutcome;

/// The outcome of a vitest check's finished run, from its output and exit code (spec s9, s10). The first that
/// applies: a line with one of vitest's broken phrases or the check's `broken_when` is `broken`, that line the
/// reason; a run killed by a signal (`exit_code` None) is `broken`; a test file that failed to load or a vitest
/// that failed to start (`build_errors`) is `failed` whatever the exit code, whether or not tests also failed (spec
/// s10 duty 5); a failed test is `failed` whatever the exit code; an exit code other than 0 is `failed`, except a
/// run in which no test ran and vitest's own guard printed `No test files found`, which it ends with exit 1; a run
/// in which no test ran is `no tests` (spec s20 item 8: a run of only skipped tests is one); anything else is
/// `proven`. The reason: `broken` gives its line (or the signal), a failed build `the build failed: ` and its first
/// errors joined by `; ` on one line, anything else is empty. The outcome carries `exit_code` as given.
/// `hung` and `not available` are decided by `run_check`, which knows it stopped the run or could not start the
/// tool; this reads only a run that ended.
pub fn vitest_verdict(output: &str, exit_code: Option<i32>, broken_when: &[String]) -> Outcome {
    let outcome = |verdict, reason: String| Outcome { verdict, reason, exit_code };
    if let Some(reason) = find_broken(output, BROKEN_PHRASES, broken_when) {
        return outcome(Verdict::Broken, reason);
    }
    let Some(code) = exit_code else {
        return outcome(Verdict::Broken, "the run was killed by a signal".to_string());
    };
    if let Some(errors) = build_errors(output) {
        return outcome(Verdict::Failed, format!("the build failed: {}", errors.join("; ")));
    }
    if read_tests(output).iter().any(|entry| entry.outcome == TestOutcome::Failed) {
        return outcome(Verdict::Failed, String::new());
    }
    let no_tests = ran_no_tests(output);
    if code != 0 && !(no_tests && found_no_test_files(output)) {
        return outcome(Verdict::Failed, String::new());
    }
    outcome(if no_tests { Verdict::NoTests } else { Verdict::Proven }, String::new())
}

/// vitest's line for a run that found no test file to run.
fn found_no_test_files(output: &str) -> bool {
    strip_colour(output).lines().any(|line| line.contains("No test files found"))
}
