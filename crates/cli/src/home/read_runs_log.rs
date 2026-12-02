//! read_runs_log: the one read of the record of runs.
//!
//! No sibling ZUT: it reads a file on disk; its test is the zone integration test in
//! `integration/stats_verb_tests.rs`.
use std::fs;
use std::path::Path;

/// The text of runs.jsonl in the state folder `state` (as `state_dir` works it out, where `append_state_log`
/// writes it); None for no state folder or a missing or unreadable file.
pub fn read_runs_log(state: Option<&Path>) -> Option<String> {
    fs::read_to_string(state?.join("runs.jsonl")).ok()
}
