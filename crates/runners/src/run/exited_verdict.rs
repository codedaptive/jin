//! `exited_verdict`: the outcome and test entries of a run that exited.

use std::ffi::OsStr;
use std::io::BufRead;

use receipts::{Outcome, Verdict};

use super::flaky_verdict::flaky_verdict;
use super::reader::Reader;
use crate::command::command_verdict;
use crate::entry::place_slashes;
use crate::runner::RunLeft;
use crate::text::RunLog;
use crate::TestEntry;

/// The outcome and test entries `reader` gives a run that exited with `code`, from its `log` (read line by line),
/// `results` (the results file opened to be read, or why it could not be opened; `None` when no file was opened),
/// the check's `broken_when` phrases and `cargo_home`, the cargo home an ordinary run uses (`None` when none of
/// `CARGO_HOME`, `HOME` and `USERPROFILE` is set), which the cargo reader names in an offline run's reason. A
/// command's outcome is `command_verdict`'s, from its exit code and `log`; its entries are those the `counted`
/// runner's `read_run` reads from `log`, whose own outcome is discarded, so they never change the verdict; none when
/// `counted` is `None` or has no `read_run`. A runner reads what the run left with its `read_run` (cargo reads the log,
/// junit the results file), and a `proven` run with an entry the test tool retried to a pass is `flaky`
/// (`flaky_verdict`); a `failed` one stays `failed` with that entry kept flaky.
/// A runner with no `read_run` gives `not available` naming it. `read_exited` then lets `cannot_execute` replace a
/// non-zero exit's outcome for exit 126 or 127, or cargo's could-not-execute line, unless the log holds a line that
/// says the run broke (`broken_line`). With `slashes`, each entry's place, a runner's or a command's counted
/// runner's, has each `\` turned into `/` (`place_slashes`), its name and message left as read; without it the
/// entries come back as read.
#[allow(clippy::too_many_arguments)] // the run's own parts, as `read_exited` holds them, and its platform's slashes
pub(crate) fn exited_verdict<'a>(
    reader: Reader,
    counted: Option<Reader>,
    broken_when: &'a [String],
    cargo_home: Option<&'a OsStr>,
    code: i32,
    log: &'a RunLog<'a>,
    results: Option<Result<Box<dyn BufRead + 'a>, String>>,
    slashes: bool,
) -> (Outcome, Vec<TestEntry>) {
    let (outcome, mut entries) = read_verdict(reader, counted, broken_when, cargo_home, code, log, results);
    if slashes {
        for place in entries.iter_mut().filter_map(|entry| entry.place.as_mut()) {
            *place = place_slashes(place);
        }
    }
    (outcome, entries)
}

/// The outcome and entries of `exited_verdict`, before any place is given `/`.
fn read_verdict<'a>(
    reader: Reader,
    counted: Option<Reader>,
    broken_when: &'a [String],
    cargo_home: Option<&'a OsStr>,
    code: i32,
    log: &'a RunLog<'a>,
    results: Option<Result<Box<dyn BufRead + 'a>, String>>,
) -> (Outcome, Vec<TestEntry>) {
    let Some(runner) = reader.runner() else {
        let entries = match counted.and_then(Reader::runner).and_then(|runner| runner.read_run) {
            Some(read_run) => read_run(RunLeft { code, log, results: None, broken_when, cargo_home }).1,
            None => Vec::new(),
        };
        return (command_verdict(Some(code), log, broken_when), entries);
    };
    match runner.read_run {
        Some(read_run) => {
            let (outcome, entries) = read_run(RunLeft { code, log, results, broken_when, cargo_home });
            (flaky_verdict(outcome, &entries), entries)
        }
        None => {
            let outcome = Outcome { verdict: Verdict::NotAvailable, reason: runner.name.to_string(), exit_code: None };
            (outcome, Vec::new())
        }
    }
}
