use receipts::{Outcome, Verdict};

use super::stats_counts::stats_counts;
use super::{collection_errors, ran_no_tests, read_tests, BROKEN_PHRASES};
use crate::broken::find_broken;
use crate::TestOutcome;

/// pytest's exit code for a session that collected no test.
const NO_TESTS_COLLECTED: i32 = 5;

/// The outcome of a pytest check's finished run, from its output and exit code (spec s9, s10). The first that
/// applies: a line with one of pytest's broken phrases or the check's `broken_when` is `broken`, that line the
/// reason; a collection error (pytest's failed build), read only on an exit code other than 0 since a passing test
/// may print an `ERROR x.py` line, is `failed` with the reason `the build failed: ` and the first errors
/// (`collection_errors`) joined by `; `, even when a test failed too (`--continue-on-collection-errors`); a failed
/// test (a failed entry, or a stats line counting failed tests) is `failed` whatever the exit code; an exit code
/// other than 0 is `failed`, except pytest's 5 ("no tests collected") in a run in which no test ran; a run in which
/// no test ran is `no tests` (spec s20 item 8: only skipped tests is `no tests`, an xfail counting as skipped);
/// anything else is `proven`. Only `broken` and a failed collection carry a reason: the receipt and `ccjin show` keep
/// it, so it is how the line that broke the run, or the first errors of a collection that failed, reach the user. A
/// failed test's own entries say what failed, so its reason is empty. The outcome carries `exit_code` as
/// `Some(code)`. A run killed by a signal, `hung` and `not available` are decided by `run_check`, which knows it
/// stopped the run or could not start the tool; this reads only a run that exited.
pub fn pytest_verdict(output: &str, code: i32, broken_when: &[String]) -> Outcome {
    let outcome = |verdict, reason: String| Outcome { verdict, reason, exit_code: Some(code) };
    if let Some(reason) = find_broken(output, BROKEN_PHRASES, broken_when) {
        return outcome(Verdict::Broken, reason);
    }
    if let Some(errors) = collection_errors(output).filter(|_| code != 0) {
        return outcome(Verdict::Failed, format!("the build failed: {}", errors.join("; ")));
    }
    let failed_test = read_tests(output).iter().any(|entry| entry.outcome == TestOutcome::Failed)
        || stats_counts(output).iter().any(|(count, word)| *count > 0 && word == "failed");
    if failed_test {
        return outcome(Verdict::Failed, String::new());
    }
    let no_tests = ran_no_tests(output);
    if code != 0 && !(code == NO_TESTS_COLLECTED && no_tests) {
        return outcome(Verdict::Failed, String::new());
    }
    outcome(if no_tests { Verdict::NoTests } else { Verdict::Proven }, String::new())
}
