//! The cargo runner (spec s10): its place in the seam (`RUNNER`) and its reading of a `cargo test` or
//! `cargo nextest` run's recorded output, and of `cargo --version` and `rustc --version` output, and whether a run's
//! output holds the line cargo prints as it compiles a crate (`Compiling <name> v<version>`, spec s8), which, with a
//! program the system protects left unwatched in a cargo learning run on macOS, is one of the conditions for a second
//! run (spec s8).
//!
//! Each test's result is read from its per-test line. Running one test at a time, libtest prints `test <name> ... `
//! before the test and its status after, so a test's child process can write onto that line and the status comes
//! alone on a later line; that status is paired with the name. The counts in libtest's `test result:` summary are
//! compared with the results read, and a gap makes the run broken when a summary counts a failed test.
//!
//! An ignored test is a skipped entry wherever the output names it: libtest's `test <name> ... ignored` line, and
//! nextest's `SKIP` line. `cargo test -q` prints an ignored test as one `i` with no name, and nextest at its default
//! status level prints no `SKIP` line, only a count (`1 skipped`), so neither run names a skipped test.

mod binary_header;
mod broken_phrases;
mod build_errors;
mod build_seconds;
mod cargo_compiled;
mod cargo_read;
mod cargo_verdict;
mod cargo_version_probe;
mod cargo_versions;
mod could_not_execute;
mod failed_command;
mod failure_details;
mod failures_list_name;
mod has_doc_test;
mod libtest_line;
mod libtest_section;
mod libtest_section_read;
mod libtest_section_settle;
mod libtest_summary;
mod manifest_entries;
mod nextest_line;
mod offline_cold_cache;
mod package_lib;
mod package_name;
mod parse_rustc_version;
mod parse_version;
mod pinning_files;
mod ran_no_tests;
mod reach_command;
mod reach_unplaced;
mod reach_words;
mod read_tests;
mod read_times;
mod runner;
mod unread_results;
mod way_finding;

#[cfg(test)]
mod binary_header_tests;
#[cfg(test)]
mod broken_phrases_tests;
#[cfg(test)]
mod build_errors_tests;
#[cfg(test)]
mod build_seconds_tests;
#[cfg(test)]
mod cargo_compiled_tests;
#[cfg(test)]
mod cargo_verdict_tests;
#[cfg(test)]
mod could_not_execute_tests;
#[cfg(test)]
mod failed_command_tests;
#[cfg(test)]
mod failure_details_tests;
#[cfg(test)]
mod failures_list_name_tests;
#[cfg(test)]
mod has_doc_test_tests;
#[cfg(test)]
mod libtest_line_tests;
#[cfg(test)]
mod libtest_section_read_tests;
#[cfg(test)]
mod libtest_section_settle_tests;
#[cfg(test)]
mod libtest_section_tests;
#[cfg(test)]
mod libtest_summary_tests;
#[cfg(test)]
mod nextest_line_tests;
#[cfg(test)]
mod offline_cold_cache_tests;
#[cfg(test)]
mod package_lib_tests;
#[cfg(test)]
mod package_name_tests;
#[cfg(test)]
mod parse_rustc_version_tests;
#[cfg(test)]
mod parse_version_tests;
#[cfg(test)]
mod pinning_files_tests;
#[cfg(test)]
mod ran_no_tests_tests;
#[cfg(test)]
mod reach_words_tests;
#[cfg(test)]
mod read_tests_tests;
#[cfg(test)]
mod read_times_tests;
#[cfg(test)]
mod unread_results_tests;
#[cfg(test)]
mod way_finding_tests;

pub use broken_phrases::BROKEN_PHRASES;
pub use build_errors::build_errors;
pub use cargo_compiled::cargo_compiled;
pub use cargo_verdict::cargo_verdict;
pub(crate) use could_not_execute::could_not_execute;
pub use failed_command::failed_command;
pub(crate) use offline_cold_cache::offline_cold_cache;
pub use parse_rustc_version::parse_rustc_version;
pub use parse_version::parse_version;
pub use pinning_files::pinning_files;
pub use ran_no_tests::ran_no_tests;
pub use read_tests::read_tests;
pub(crate) use runner::RUNNER;
