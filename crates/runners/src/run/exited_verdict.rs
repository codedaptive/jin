//! `exited_verdict`: the outcome and test entries of a run that exited.

use receipts::Outcome;

use super::reader::Reader;
use crate::cargo::{cargo_verdict, read_tests};
use crate::command::command_verdict;
use crate::junit::{junit_verdict, read_junit};
use crate::TestEntry;

/// The outcome and test entries `reader` gives a run that exited with `code`, from its logged `output` and the
/// check's `broken_when` phrases. Cargo reads the output; a command gives no entries. JUnit reads `results`, the
/// results file's text or why it could not be read; `None`, no file read at all, is `broken` like an unreadable
/// one (spec s10). The outcome's exit code is `code`.
pub(crate) fn exited_verdict(
    reader: Reader,
    broken_when: &[String],
    code: i32,
    output: &str,
    results: Option<Result<String, String>>,
) -> (Outcome, Vec<TestEntry>) {
    match reader {
        Reader::Cargo => (cargo_verdict(output, Some(code), broken_when), read_tests(output)),
        Reader::Command => (command_verdict(Some(code), output, broken_when), Vec::new()),
        Reader::Junit => {
            let read = results
                .unwrap_or_else(|| Err("no results file was read".to_string()))
                .and_then(|text| read_junit(&text));
            let outcome = junit_verdict(&read, Some(code), output, broken_when);
            (outcome, read.unwrap_or_default())
        }
    }
}
