use receipts::{Outcome, Verdict};

use super::build_errors::build_errors;
use super::go_broken::go_broken;
use super::ran_no_tests::ran_no_tests;
use super::transcript::transcript;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// The outcome of a go check's finished run, from its log, the test `entries` `read_tests` reads from that log, and
/// its exit code (spec s9, s10). The first that applies:
/// the line of its `transcript` `go_broken` finds (go's broken phrases, except a module lookup `module_absent` reads
/// as the code's fault; a full-disk line; go's failed module lookups; the check's `broken_when`) is `broken`, that line
/// the reason (read from the transcript so a `-json` run's reason is the line go printed, not its event); a run killed
/// by a signal (`exit_code` None) is `broken`; a build that failed (`build_errors`) with an exit code other than 0 is
/// `failed`, its reason `the build failed: ` and the first build errors joined by `; ` (as cargo's and swift's), even
/// when another package's tests also failed (their entries still say so); a failed entry is `failed` whatever the exit
/// code; any other exit code but 0 is `failed`; a run in which no test ran is `no tests`; anything else is `proven`.
/// The reason is empty but for `broken` and a failed build; the outcome carries `exit_code` as given. The build errors
/// are read only on an exit code other than 0, each rule in a pass of its own over the log.
pub(crate) fn go_verdict(
    log: &RunLog<'_>,
    entries: &[TestEntry],
    exit_code: Option<i32>,
    broken_when: &[String],
) -> Outcome {
    let outcome = |verdict, reason: String| Outcome { verdict, reason, exit_code };
    if let Some(reason) = go_broken(transcript(log), broken_when) {
        return outcome(Verdict::Broken, reason);
    }
    let Some(code) = exit_code else {
        return outcome(Verdict::Broken, "the run was killed by a signal".to_string());
    };
    if let Some(errors) = (code != 0).then(|| build_errors(log)).flatten() {
        return outcome(Verdict::Failed, format!("the build failed: {}", errors.join("; ")));
    }
    if code != 0 || entries.iter().any(|entry| entry.outcome == TestOutcome::Failed) {
        return outcome(Verdict::Failed, String::new());
    }
    outcome(if ran_no_tests(log, entries) { Verdict::NoTests } else { Verdict::Proven }, String::new())
}
