//! read_state_log: the one read of a log in the state folder: the record of runs and the savings log.
//!
//! No sibling ZUT: it reads a file on disk; its test is the zone integration test in
//! `integration/stats_verb_tests.rs`.
use std::fs;
use std::path::Path;

/// The text of the log `name` in the state folder `state` (as `state_dir` works it out, where `append_state_log`
/// writes it); None for no state folder or a missing or unreadable file.
pub fn read_state_log(state: Option<&Path>, name: &str) -> Option<String> {
    fs::read_to_string(state?.join(name)).ok()
}
