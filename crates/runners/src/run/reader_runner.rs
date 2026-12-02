//! `Reader::runner`: the registry of runners, the one place that lists them (spec s10).
//!
//! No sibling unit tests: `run/pinning_files_for_tests.rs`, `run/reader_for_tests.rs` and
//! `run/exited_verdict_tests.rs` read every runner through it.

use super::reader::Reader;
use crate::runner::Runner;

impl Reader {
    /// Every reader that is a runner, in the order a runner's name is looked up.
    pub(crate) const RUNNERS: [Reader; 6] =
        [Reader::Cargo, Reader::Junit, Reader::Swift, Reader::Pytest, Reader::Go, Reader::Vitest];

    /// The runner this reader reads with; `None` for `Command`, which reads the exit code.
    pub(crate) fn runner(self) -> Option<&'static Runner> {
        match self {
            Reader::Cargo => Some(&crate::cargo::RUNNER),
            Reader::Junit => Some(&crate::junit::RUNNER),
            Reader::Swift => Some(&crate::swift::RUNNER),
            Reader::Pytest => Some(&crate::pytest::RUNNER),
            Reader::Go => Some(&crate::go::RUNNER),
            Reader::Vitest => Some(&crate::vitest::RUNNER),
            Reader::Command => None,
        }
    }
}
