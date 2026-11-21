//! `Reader`: which reading an exited run gets.

/// Which reader turns an exited run into an outcome and test entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reader {
    /// A `test` check run by cargo: its output is read.
    Cargo,
    /// A `test` check whose results are a JUnit XML file.
    Junit,
    /// A `command` check: its exit code is the verdict, unless a `broken_when` phrase breaks it.
    Command,
}
