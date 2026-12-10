use receipts::{Outcome, Verdict};

use crate::broken::find_broken;
use crate::text::RunLog;

/// The outcome of a `command` check's run (spec s10). A line of `log`, colour stripped, with a full-disk line
/// (`find_broken`'s shared list) or one of the check's `broken_when` phrases makes it `broken` whatever the exit
/// code, with that line as the reason; so does a run killed by a signal (`exit_code` None).
/// Otherwise exit 0 is `proven` and any other code `failed`, with an empty reason (`read_exited` then lets
/// `cannot_execute` replace a non-zero exit's outcome for exit 126 or 127, or cargo's could-not-execute line, unless a
/// broken phrase broke the run). It gives an outcome only: the test entries the check's runner reads from the output
/// never change it, so a `command` check is never `no tests`. The outcome carries `exit_code` as given.
pub fn command_verdict(exit_code: Option<i32>, log: &RunLog<'_>, broken_when: &[String]) -> Outcome {
    let (verdict, reason) = match (find_broken(log.plain_lines(), &[], broken_when), exit_code) {
        (Some(reason), _) => (Verdict::Broken, reason),
        (None, None) => (Verdict::Broken, "the run was killed by a signal".to_string()),
        (None, Some(0)) => (Verdict::Proven, String::new()),
        (None, Some(_)) => (Verdict::Failed, String::new()),
    };
    Outcome { verdict, reason, exit_code }
}
