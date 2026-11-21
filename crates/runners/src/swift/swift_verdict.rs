use receipts::{Outcome, Verdict};

use super::{build_errors, ran_no_tests, read_tests, BROKEN_PHRASES};
use crate::broken::find_broken;
use crate::TestOutcome;

/// The outcome of a swift check's finished run, from its output and exit code (spec s9, s10). The first that
/// applies: a line with one of the swift runner's broken phrases or the check's `broken_when` is `broken`, that
/// line the reason; a run killed by a signal (`exit_code` None) is `broken`; a build that failed (an exit code
/// other than 0, which SwiftPM gives one with `error: Build failed`, and errors `build_errors` reads) is `failed`,
/// its reason `the build failed: ` and those first errors joined by `; ` on one line, checked before failed tests
/// since a failed build leaves its tests unrun; a failed test is `failed` whatever the exit code, and any other
/// exit code than 0 is `failed`, both with an empty reason; a run in which no test ran is `no tests`; anything
/// else is `proven`. The reason is empty but for `broken` and a failed build; the outcome carries `exit_code` as
/// given. `hung` and `not available` are decided by `run_check`, which knows it stopped the run or could not
/// start the tool.
pub fn swift_verdict(output: &str, exit_code: Option<i32>, broken_when: &[String]) -> Outcome {
    let outcome = |verdict, reason: String| Outcome { verdict, reason, exit_code };
    if let Some(reason) = find_broken(output, BROKEN_PHRASES, broken_when) {
        return outcome(Verdict::Broken, reason);
    }
    let Some(code) = exit_code else {
        return outcome(Verdict::Broken, "the run was killed by a signal".to_string());
    };
    if let Some(errors) = (code != 0).then(|| build_errors(output)).flatten() {
        return outcome(Verdict::Failed, format!("the build failed: {}", errors.join("; ")));
    }
    if code != 0 || read_tests(output).iter().any(|entry| entry.outcome == TestOutcome::Failed) {
        return outcome(Verdict::Failed, String::new());
    }
    outcome(if ran_no_tests(output) { Verdict::NoTests } else { Verdict::Proven }, String::new())
}
