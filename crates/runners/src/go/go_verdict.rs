use receipts::{Outcome, Verdict};

use super::broken_phrases::BROKEN_PHRASES;
use super::build_errors::build_errors;
use super::ran_no_tests::ran_no_tests;
use super::read_tests::read_tests;
use super::transcript::transcript;
use crate::broken::find_broken;
use crate::TestOutcome;

/// The outcome of a go check's finished run, from its output and exit code (spec s9, s10). The first that applies:
/// a line of its `transcript` with one of go's broken phrases or the check's `broken_when` is `broken`, that line
/// the reason (read from the transcript so a `-json` run's reason is the line go printed, not its event); a run
/// killed by a signal (`exit_code` None) is `broken`; a build that failed (`build_errors`) with an exit code other
/// than 0 is `failed`, its reason `the build failed: ` and the first build errors joined by `; ` (as cargo's and
/// swift's), even when another package's tests also failed (their entries still say so); a failed test is `failed`
/// whatever the exit code; any other exit code but 0 is `failed`; a run in which no test ran is `no tests`;
/// anything else is `proven`. The reason is empty but for `broken` and a failed build; the outcome carries
/// `exit_code` as given.
pub(crate) fn go_verdict(output: &str, exit_code: Option<i32>, broken_when: &[String]) -> Outcome {
    let outcome = |verdict, reason: String| Outcome { verdict, reason, exit_code };
    if let Some(reason) = find_broken(&transcript(output), BROKEN_PHRASES, broken_when) {
        return outcome(Verdict::Broken, reason);
    }
    let Some(code) = exit_code else {
        return outcome(Verdict::Broken, "the run was killed by a signal".to_string());
    };
    if let Some(errors) = build_errors(output).filter(|_| code != 0) {
        return outcome(Verdict::Failed, format!("the build failed: {}", errors.join("; ")));
    }
    if code != 0 || read_tests(output).iter().any(|entry| entry.outcome == TestOutcome::Failed) {
        return outcome(Verdict::Failed, String::new());
    }
    outcome(if ran_no_tests(output) { Verdict::NoTests } else { Verdict::Proven }, String::new())
}
