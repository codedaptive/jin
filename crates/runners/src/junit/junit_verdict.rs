use crate::broken::find_broken;
use crate::{TestEntry, TestOutcome, Verdict};

/// The verdict of a run whose results are a JUnit XML file, from what reading that file gave (`read_junit`), the
/// run's exit code (`None` when a signal ended it), its output and the check's `broken_when` phrases. The first
/// that applies: a `broken_when` line in the output is Broken with that line; results that could not be read are
/// Broken with the reason, never a pass (spec s10); a run killed by a signal is Broken; any failed test or an exit
/// code other than 0 is Failed; no test that passed (none at all, or only skipped ones) is NoTests; else Proven.
pub fn junit_verdict(
    read: &Result<Vec<TestEntry>, String>,
    exit_code: Option<i32>,
    output: &str,
    broken_when: &[String],
) -> Verdict {
    if let Some(reason) = find_broken(output, &[], broken_when) {
        return Verdict::Broken { reason };
    }
    let entries = match read {
        Ok(entries) => entries,
        Err(reason) => return Verdict::Broken { reason: reason.clone() },
    };
    let Some(code) = exit_code else {
        return Verdict::Broken { reason: "the run was killed by a signal".to_string() };
    };
    if code != 0 || entries.iter().any(|entry| entry.outcome == TestOutcome::Failed) {
        return Verdict::Failed;
    }
    if !entries.iter().any(|entry| entry.outcome == TestOutcome::Passed) {
        return Verdict::NoTests;
    }
    Verdict::Proven
}
