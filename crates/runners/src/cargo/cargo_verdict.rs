use super::{build_errors, ran_no_tests, read_tests, BROKEN_PHRASES};
use crate::broken::find_broken;
use crate::text::strip_colour;
use crate::{TestOutcome, Verdict};

/// The verdict of a cargo check's finished run, from its output and exit code (spec s9, s10). The first that
/// applies: a line with one of cargo's broken phrases or the check's `broken_when` is `broken`, that line the
/// reason; a run killed by a signal (`exit_code` None) is `broken`; a failed test is `failed` whatever the exit
/// code; a build that failed is `failed`, read only on an exit code other than 0, since cargo cannot finish a
/// failed build with 0 and a passing test may print an `error[E...]` line (a build's first errors are
/// `build_errors`'); an exit code other than 0 is `failed`, except a run in which no test ran and nextest's own
/// no-tests guard printed `error: no tests to run` (spec s20 item 8: only skipped tests is `no tests`); a run in
/// which no test ran is `no tests`; anything else is `proven`. `hung` and `not available` are decided by whoever
/// ran the program, which knows it stopped the run or could not start the tool; this reads only a run that ended.
pub fn cargo_verdict(output: &str, exit_code: Option<i32>, broken_when: &[String]) -> Verdict {
    if let Some(reason) = find_broken(output, BROKEN_PHRASES, broken_when) {
        return Verdict::Broken { reason };
    }
    let Some(code) = exit_code else {
        return Verdict::Broken { reason: "the run was killed by a signal".to_string() };
    };
    if read_tests(output).iter().any(|entry| entry.outcome == TestOutcome::Failed)
        || (code != 0 && build_errors(output).is_some())
    {
        return Verdict::Failed;
    }
    let no_tests = ran_no_tests(output);
    if code != 0 && !(no_tests && nextest_found_no_tests(output)) {
        return Verdict::Failed;
    }
    if no_tests {
        Verdict::NoTests
    } else {
        Verdict::Proven
    }
}

/// nextest's line, at the start of a line, for a run whose guard (`--no-tests=fail`, its default) found nothing
/// to run, which it ends with a non-zero exit.
fn nextest_found_no_tests(output: &str) -> bool {
    strip_colour(output).lines().any(|line| line.starts_with("error: no tests to run"))
}
