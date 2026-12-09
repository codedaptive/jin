//! `Reader::report_command`: the runner's reporting flag added to a check's command (spec s10: one entry per test).
//!
//! No sibling unit tests: it holds only the match; `run/run_command_tests.rs` proves it through the command a
//! check's run starts.

use super::reader::Reader;

/// A runner's way to add its reporting flag: the check's words in, the words to run out.
pub(crate) type ReportCommand = fn(&[String]) -> Vec<String>;

impl Reader {
    /// The runner's own way to add its reporting flag to a check's words, so a check written plainly names each test
    /// it ran (spec s10: one entry per test). The function returns the words unchanged unless the run starts the tool
    /// itself (pytest, vitest or go, directly or through a launcher). `None` for a runner whose plain run already names
    /// each test (in its output, or in JUnit's results file), and for `Command`. It sits here, beside the seam
    /// (`Reader::runner`), rather than as a `Runner` field, since only the command a run starts uses it.
    pub(crate) fn report_command(self) -> Option<ReportCommand> {
        match self {
            Reader::Pytest => Some(crate::pytest::report_command),
            Reader::Go => Some(crate::go::report_command),
            Reader::Vitest => Some(crate::vitest::report_command),
            Reader::Cargo | Reader::Junit | Reader::Swift | Reader::Command => None,
        }
    }
}
