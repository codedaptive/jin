//! The go runner (spec s10): its place in the seam (`RUNNER`) and its reading of a `go test` run's output, plain,
//! `-v` or `-json`: one entry per test and subtest, no tests, a failed build, and go's broken
//! phrases; the `-run` command for a named set; go's version from `go version`; and go's module pins.

mod broken_phrases;
mod build_errors;
mod failure_detail;
mod go_event;
mod go_read;
mod go_verdict;
mod go_version_probe;
mod go_versions;
mod json_entries;
mod named_command;
mod parse_event;
mod parse_go_version;
mod pinning_files;
mod plain_entries;
mod ran_no_tests;
mod read_tests;
mod run_pattern;
mod runner;
mod transcript;

#[cfg(test)]
mod build_errors_tests;
#[cfg(test)]
mod failure_detail_tests;
#[cfg(test)]
mod go_verdict_tests;
#[cfg(test)]
mod go_version_probe_tests;
#[cfg(test)]
mod go_versions_tests;
#[cfg(test)]
mod json_entries_tests;
#[cfg(test)]
mod named_command_tests;
#[cfg(test)]
mod parse_event_tests;
#[cfg(test)]
mod parse_go_version_tests;
#[cfg(test)]
mod pinning_files_tests;
#[cfg(test)]
mod plain_entries_tests;
#[cfg(test)]
mod ran_no_tests_tests;
#[cfg(test)]
mod read_tests_tests;
#[cfg(test)]
mod run_pattern_tests;
#[cfg(test)]
mod transcript_tests;

pub(crate) use runner::RUNNER;
