use receipts::{Outcome, Verdict};

use super::unread_results::unread_results;
use super::{build_errors, ran_no_tests, read_tests, BROKEN_PHRASES};
use crate::broken::find_broken;
use crate::text::strip_colour;
use crate::TestOutcome;

/// The outcome of a cargo check's finished run, from its output and exit code (spec s9, s10). The first that
/// applies: a line with one of cargo's broken phrases or the check's `broken_when` is `broken`, that line the
/// reason; a run killed by a signal (`exit_code` None) is `broken`; a run with results that could not be read
/// (`unread_results`: a libtest summary counting other than the per-test results read) is `broken`, the reason
/// naming each gap; a build that failed is `failed`, its reason `the build failed: ` and the first errors
/// `build_errors` reads, joined by `; ` on one line, checked before failed tests since a failed build leaves its
/// tests unrun, and read only on an exit code other than 0, since cargo cannot finish a failed build with 0 and a
/// passing test may print an `error[E...]` line; a failed test is `failed` whatever the exit code, its reason
/// empty; an exit code other than 0 is `failed`, except a run in which no test ran and nextest's own no-tests
/// guard printed `error: no tests to run` (spec s20 item 8: only skipped tests is `no tests`); a run in which no
/// test ran is `no tests`; anything else is `proven`. The reason is empty but for `broken` and a failed build; the
/// outcome carries `exit_code` as given. `hung` and `not available` are decided by `run_check`, which knows it
/// stopped the run or could not start the tool; this reads only a run that ended.
pub fn cargo_verdict(output: &str, exit_code: Option<i32>, broken_when: &[String]) -> Outcome {
    let outcome = |verdict, reason: String| Outcome { verdict, reason, exit_code };
    if let Some(reason) = find_broken(output, BROKEN_PHRASES, broken_when) {
        return outcome(Verdict::Broken, reason);
    }
    let Some(code) = exit_code else {
        return outcome(Verdict::Broken, "the run was killed by a signal".to_string());
    };
    if let Some(reason) = unread_results(output) {
        return outcome(Verdict::Broken, reason);
    }
    if let Some(errors) = (code != 0).then(|| build_errors(output)).flatten() {
        return outcome(Verdict::Failed, format!("the build failed: {}", errors.join("; ")));
    }
    if read_tests(output).iter().any(|entry| entry.outcome == TestOutcome::Failed) {
        return outcome(Verdict::Failed, String::new());
    }
    let no_tests = ran_no_tests(output);
    if code != 0 && !(no_tests && nextest_found_no_tests(output)) {
        return outcome(Verdict::Failed, String::new());
    }
    outcome(if no_tests { Verdict::NoTests } else { Verdict::Proven }, String::new())
}

/// nextest's line, at the start of a line, for a run whose guard (`--no-tests=fail`, its default) found nothing
/// to run, which it ends with a non-zero exit.
fn nextest_found_no_tests(output: &str) -> bool {
    strip_colour(output).lines().any(|line| line.starts_with("error: no tests to run"))
}
