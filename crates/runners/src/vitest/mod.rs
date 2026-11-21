//! The vitest runner (spec s10): its place in the seam (`RUNNER`) and its reading of a vitest run's logged output,
//! from the verbose reporter (one line per test) and the default reporter (its `Failed Tests` and `Failed Suites`
//! sections and its `Tests` summary), as vitest 4 prints them, and of `node --version` and
//! `vitest --version` output. The test data under `samples/` is real recorded vitest 4.1.11 or 4.1.12 output where a
//! recorded log had the case, and written from vitest 4.1.12's reporter source where none did; each test file says which.

mod broken_phrases;
mod build_errors;
mod failed_command;
mod pinning_files;
mod ran_no_tests;
mod read_tests;
mod runner;
mod test_name;
mod vitest_read;
mod vitest_verdict;
mod vitest_version_probe;
mod vitest_versions;

#[cfg(test)]
mod broken_phrases_tests;
#[cfg(test)]
mod build_errors_tests;
#[cfg(test)]
mod failed_command_tests;
#[cfg(test)]
mod pinning_files_tests;
#[cfg(test)]
mod ran_no_tests_tests;
#[cfg(test)]
mod read_tests_tests;
#[cfg(test)]
mod test_name_tests;
#[cfg(test)]
mod vitest_verdict_tests;
#[cfg(test)]
mod vitest_version_probe_tests;
#[cfg(test)]
mod vitest_versions_tests;

pub use broken_phrases::BROKEN_PHRASES;
pub use build_errors::build_errors;
pub use failed_command::failed_command;
pub use pinning_files::pinning_files;
pub use ran_no_tests::ran_no_tests;
pub use read_tests::read_tests;
pub(crate) use runner::RUNNER;
pub use vitest_verdict::vitest_verdict;
