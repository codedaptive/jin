//! `read_exited`: the reader's outcome for a run that exited, from what it left on disk.
//!
//! No sibling unit tests: it reads real files, which a unit test may not. Its decisions are `exited_verdict`'s,
//! which has its own tests; it is proved by `tests/run_check`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use checks::Check;
use receipts::{Outcome, Verdict};

use super::exited_verdict::exited_verdict;
use super::reader::Reader;
use crate::TestEntry;

/// The reader's outcome and entries for a run that exited with `code`, from the log and, for JUnit, the results
/// file at `results`, and that file's path when it was read. A log that cannot be read is `broken`.
pub(crate) fn read_exited(
    check: &Check,
    reader: Reader,
    code: i32,
    log: &Path,
    results: Option<PathBuf>,
) -> (Outcome, Vec<TestEntry>, Option<PathBuf>) {
    let output = match fs::read(log) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) => {
            let reason = format!("could not read the run's log: {error}");
            return (Outcome { verdict: Verdict::Broken, reason, exit_code: Some(code) }, Vec::new(), None);
        }
    };
    let shown = check.results.as_deref().unwrap_or_default();
    let text = results.as_deref().map(|path| match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Err(format!("the run wrote no results file at {shown}")),
        Err(error) => Err(format!("could not read the results file {shown}: {error}")),
    });
    let read = results.filter(|_| matches!(text, Some(Ok(_))));
    let (outcome, entries) = exited_verdict(reader, &check.broken_when, code, &output, text);
    (outcome, entries, read)
}
