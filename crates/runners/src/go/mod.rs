//! The go runner (spec s10): its place in the seam (`RUNNER`) and its reading of a `go test` run's output, plain,
//! `-v` or `-json`: one entry per test and subtest it names, no tests, a failed build, and go's broken
//! phrases and failed module lookups; the `-run` command for a named set; the package command for a set of test
//! files (`reach_command`) and the files go reads by name (`reach_unplaced`); the command with `-v` added
//! (`report_command`); go's version from `go version`; and go's module pins.
//!
//! `-json` and `-v` name every passed and skipped test (a `pass` or `skip` event, a `--- PASS:` or `--- SKIP:`
//! line). Output of `go test` without `-v` names only failed tests, so it gives no passed or skipped entries; the
//! runner adds `-v` to a `go test` run that asks for no per-test lines (`report_command`), so a plainly written
//! check is read from its `-v` lines.

mod after_position;
mod broken_phrases;
mod build_errors;
mod failure_detail;
mod failure_detail_add;
mod failure_detail_found;
mod go_broken;
mod go_event;
mod go_read;
mod go_verdict;
mod go_version_probe;
mod go_versions;
mod indent;
mod is_go_launcher;
mod json_entries;
mod module_absent;
mod module_error;
mod module_fetch_broken;
mod named_command;
mod parse_event;
mod parse_go_version;
mod pending_failure;
mod pending_failure_read;
mod pinning_files;
mod plain_entries;
mod ran_no_tests;
mod reach_command;
mod reach_unplaced;
mod read_times;
mod read_tests;
mod report_command;
mod result_line;
mod run_pattern;
mod runner;
mod transcript;
mod transcript_lines;
mod transcript_lines_next;
mod word;

#[cfg(test)]
mod after_position_tests;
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
mod module_error_tests;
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
mod reach_command_tests;
#[cfg(test)]
mod read_tests_tests;
#[cfg(test)]
mod read_times_tests;
#[cfg(test)]
mod report_command_tests;
#[cfg(test)]
mod result_line_tests;
#[cfg(test)]
mod run_pattern_tests;
#[cfg(test)]
mod transcript_tests;
#[cfg(test)]
mod word_tests;

pub(crate) use go_broken::go_broken;
pub(crate) use go_version_probe::go_version_probe;
pub(crate) use parse_go_version::parse_go_version;
pub(crate) use report_command::report_command;
pub(crate) use runner::RUNNER;
pub(crate) use transcript::transcript;
