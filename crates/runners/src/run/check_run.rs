//! `CheckRun`: what one run of a check gives.

use std::path::PathBuf;

use crate::TestEntry;

/// One run of a check: its outcome, the test entries its reader found, whether a `command` check's tests went
/// uncounted, procio's report of the run, the covered code's hash before and after it, the tests that went missing,
/// where the results file it read is now, and where it moved an earlier results file in the repository's store. The
/// default is a run with no verdict: `broken` with no reason, nothing started (`report` `None`), no hashes, no
/// entries, tests not marked uncounted, no missing tests, no results file and no moved file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CheckRun {
    /// What the run says about the code: its verdict, the reason, and the exit code where it had one.
    pub outcome: receipts::Outcome,
    /// One entry per test the reader found, flaky where a test failed and then passed, on Jin's one rerun of the
    /// failing tests or on the test tool's own retry; for a `command` check, the entries its runner read from the
    /// output, which never change its verdict; empty for a run that did not exit.
    pub entries: Vec<TestEntry>,
    /// True for a started `command` check's run whose runner read no test entries (none named or worked out, none
    /// found in the output, or the run hung or was killed), so the receipt says its tests were not counted rather
    /// than 0 (spec s7, s10); false otherwise: nothing started, the default, and every `measure` check's run.
    pub tests_not_counted: bool,
    /// How the run ended, its wall and CPU time; `None` when nothing was started.
    pub report: Option<procio::RunReport>,
    /// The covered-code hash the run was keyed on; `None` only when the covered code could not be read.
    pub code_before: Option<String>,
    /// The covered-code hash taken again after the run (in the sealed copy for a sealed run); `None` when nothing
    /// ran or the covered code could not be read again.
    pub code_after: Option<String>,
    /// The tests on the caller's last list that did not run this time: a fact beside the outcome that never
    /// changes it (spec s9).
    pub missing: Vec<String>,
    /// Where the results file the reader read is now (moved into scratch for a sealed run); `None` when the
    /// reader has none or nothing ran.
    pub results_file: Option<PathBuf>,
    /// Where this run moved an earlier results file in the repository's store,
    /// `<repo>/.jin/moved-results/<unix-millis>[-n]/<name>`; `None` when there was none, the reader has no results
    /// file, the run never got that far, or the run was sealed or a reproduction, which move nothing in the
    /// repository.
    pub moved_results: Option<PathBuf>,
}
