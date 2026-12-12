//! The swift runner (spec s10): its place in the seam (`RUNNER`) and its reading of a `swift test` run's recorded
//! output, XCTest's and Swift Testing's, and of `swift --version` output. It reads `swift test` output from either
//! SwiftPM build system (native or Swift Build); a run that exits 0 with none of the lines it knows is `broken`
//! (`swift_verdict.rs`).
//!
//! Under `swift test --parallel`, XCTest prints `[i/n] Testing` progress lines for skipped tests too, so the reader
//! does not count them as passes (`xctest_entries.rs`); a parallel run whose only tests are passing XCTests
//! therefore reads as `no tests` (`ran_no_tests.rs`).
//!
//! Without `--parallel`, XCTest's `Test Case '<test>' skipped` line names a skipped test; with it, XCTest prints no
//! such line, so a parallel run gives no skipped XCTest entries. Swift Testing prints `Test <name> skipped` in
//! either run, so its skipped tests are skipped entries.

mod after_count;
mod broken_phrases;
mod build_errors;
mod build_seconds;
mod filter_command;
mod filter_name;
mod is_place;
mod issue;
mod issue_line;
mod issue_wants;
mod parse_swift_version;
mod pinning_files;
mod ran_no_tests;
mod read_issues;
mod read_times;
mod read_tests;
mod runner;
mod swift_read;
mod swift_verdict;
mod swift_versions;
mod testing_entries;
mod testing_name;
mod xctest_entries;

#[cfg(test)]
mod broken_phrases_tests;
#[cfg(test)]
mod build_errors_tests;
#[cfg(test)]
mod build_seconds_tests;
#[cfg(test)]
mod filter_command_tests;
#[cfg(test)]
mod filter_name_tests;
#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod is_place_tests;
#[cfg(test)]
mod parse_swift_version_tests;
#[cfg(test)]
mod pinning_files_tests;
#[cfg(test)]
mod ran_no_tests_tests;
#[cfg(test)]
mod read_times_tests;
#[cfg(test)]
mod read_tests_tests;
#[cfg(test)]
mod swift_verdict_tests;
#[cfg(test)]
mod swift_versions_tests;

pub use broken_phrases::BROKEN_PHRASES;
pub use build_errors::build_errors;
pub use filter_command::filter_command;
pub use parse_swift_version::parse_swift_version;
pub use pinning_files::pinning_files;
pub use ran_no_tests::ran_no_tests;
pub use read_tests::read_tests;
pub use swift_verdict::swift_verdict;
pub use testing_entries::testing_entries;
pub use testing_name::testing_name;
pub use xctest_entries::xctest_entries;
pub(crate) use runner::RUNNER;
