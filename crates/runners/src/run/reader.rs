//! `Reader`: which reading an exited run gets.

/// Which reader turns an exited run into an outcome and test entries: a registered runner (`Reader::RUNNERS`), or
/// the exit code of a `command` check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reader {
    /// A `test` check run by cargo: its output is read.
    Cargo,
    /// A `test` check whose results are a JUnit XML file.
    Junit,
    /// A `test` check run by `swift test`.
    Swift,
    /// A `test` check run by pytest.
    Pytest,
    /// A `test` check run by `go test`.
    Go,
    /// A `test` check run by vitest.
    Vitest,
    /// A `command` check: its exit code is the verdict, unless a `broken_when` phrase breaks it.
    Command,
}
