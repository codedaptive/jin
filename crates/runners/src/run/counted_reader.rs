//! `counted_reader`: the runner that counts a `command` check's tests from its output (spec s10, s7).

use checks::{Check, Kind};

use super::reader::Reader;
use super::reader_named::reader_named;

/// The runner whose `read_run` reads test entries from a `command` check's output: the check's `runner`, named in
/// the check or worked out from its `run`. `None` for any other kind, for no runner or one Jin does not register,
/// and for a runner with no `read_run` or one read from a results file (no results file is moved aside or read for
/// a `command` check).
pub(crate) fn counted_reader(check: &Check) -> Option<Reader> {
    if check.kind != Kind::Command {
        return None;
    }
    reader_named(check.runner.as_deref()?).filter(|reader| {
        reader.runner().is_some_and(|runner| runner.read_run.is_some() && !runner.results_file)
    })
}
