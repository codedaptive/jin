use receipts::{Outcome, Verdict};

use crate::broken::find_broken;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// The outcome of a run whose results are a JUnit XML file, from what reading that file gave (`read_junit`), the
/// run's exit code (`None` when a signal ended it), its `log` and the check's `broken_when` phrases. The first that
/// applies: a `broken_when` line or a full-disk line (`find_broken`'s shared list) in the log, its colour stripped, is
/// Broken with that line; results that could not be read are Broken with the reason, never a pass (spec s10); a run
/// killed by a signal is Broken; any failed test or an exit code other than 0 is Failed; no test that passed (none at
/// all, or only skipped ones) is NoTests; else Proven, flaky entries included: `exited_verdict`
/// (`src/run/exited_verdict.rs`) makes a Proven run with a flaky entry `flaky`. The reason is empty but for Broken;
/// the outcome carries `exit_code` as given.
pub fn junit_verdict(
    read: &Result<Vec<TestEntry>, String>,
    exit_code: Option<i32>,
    log: &RunLog<'_>,
    broken_when: &[String],
) -> Outcome {
    let outcome = |verdict, reason: String| Outcome { verdict, reason, exit_code };
    if let Some(reason) = find_broken(log.plain_lines(), &[], broken_when) {
        return outcome(Verdict::Broken, reason);
    }
    let entries = match read {
        Ok(entries) => entries,
        Err(reason) => return outcome(Verdict::Broken, reason.clone()),
    };
    let Some(code) = exit_code else {
        return outcome(Verdict::Broken, "the run was killed by a signal".to_string());
    };
    if code != 0 || entries.iter().any(|entry| entry.outcome == TestOutcome::Failed) {
        return outcome(Verdict::Failed, String::new());
    }
    if !entries.iter().any(|entry| entry.outcome == TestOutcome::Passed) {
        return outcome(Verdict::NoTests, String::new());
    }
    outcome(Verdict::Proven, String::new())
}
