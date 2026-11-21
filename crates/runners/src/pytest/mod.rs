//! The pytest runner (spec s10): pytest, and unittest through it. Its place in the seam (`RUNNER`), its pins, its
//! reading of `pytest --version` output, its command for a named set of tests, and its reading of a run's output:
//! one entry per node id, whether no test ran, the collection errors, the broken phrases and the verdict.

mod broken_phrases;
mod collection_errors;
mod failed_command;
mod parse_version;
mod pinning_files;
mod pytest_read;
mod pytest_verdict;
mod pytest_version_probe;
mod pytest_versions;
mod ran_no_tests;
mod read_tests;
mod runner;
mod stats_counts;

#[cfg(test)]
mod broken_phrases_tests;
#[cfg(test)]
mod collection_errors_tests;
#[cfg(test)]
mod failed_command_tests;
#[cfg(test)]
mod parse_version_tests;
#[cfg(test)]
mod pinning_files_tests;
#[cfg(test)]
mod pytest_read_tests;
#[cfg(test)]
mod pytest_verdict_tests;
#[cfg(test)]
mod pytest_version_probe_tests;
#[cfg(test)]
mod pytest_versions_tests;
#[cfg(test)]
mod ran_no_tests_tests;
#[cfg(test)]
mod read_tests_tests;
#[cfg(test)]
mod recorded_runs;
#[cfg(test)]
mod stats_counts_tests;

pub use broken_phrases::BROKEN_PHRASES;
pub use collection_errors::collection_errors;
pub use failed_command::failed_command;
pub use parse_version::parse_version;
pub use pinning_files::pinning_files;
pub use pytest_verdict::pytest_verdict;
pub use ran_no_tests::ran_no_tests;
pub use read_tests::read_tests;
pub(crate) use runner::RUNNER;
