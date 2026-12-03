//! `exited_verdict`: the outcome and test entries of a run that exited.

use receipts::{Outcome, Verdict};

use super::flaky_verdict::flaky_verdict;
use super::reader::Reader;
use crate::command::command_verdict;
use crate::runner::RunLeft;
use crate::TestEntry;

/// The outcome and test entries `reader` gives a run that exited with `code`, from its logged `output`, `results`
/// (the results file's text or why it could not be read; `None` when no file was read) and the check's
/// `broken_when` phrases. A command gives no entries; a runner reads what the run left with its `read_run` (cargo
/// reads the output, junit the results file), and a `proven` run with an entry the test tool retried to a pass is
/// `flaky` (`flaky_verdict`); a `failed` one stays `failed` with that entry kept flaky. A runner with no `read_run`
/// gives `not available` naming it.
pub(crate) fn exited_verdict(
    reader: Reader,
    broken_when: &[String],
    code: i32,
    output: &str,
    results: Option<Result<String, String>>,
) -> (Outcome, Vec<TestEntry>) {
    let Some(runner) = reader.runner() else {
        return (command_verdict(Some(code), output, broken_when), Vec::new());
    };
    match runner.read_run {
        Some(read_run) => {
            let (outcome, entries) = read_run(RunLeft { code, output, results, broken_when });
            (flaky_verdict(outcome, &entries), entries)
        }
        None => {
            let outcome = Outcome { verdict: Verdict::NotAvailable, reason: runner.name.to_string(), exit_code: None };
            (outcome, Vec::new())
        }
    }
}
