//! `IssueWants`: the Swift Testing entries that wait for the first issue recorded for them.
//!
//! No sibling unit tests: it holds no logic. It is read by `read_issues.rs`, proved by `read_tests_tests.rs`
//! through `read_tests`.

use std::collections::HashMap;

/// The entries whose place and message, and for a row its function ended, whether it failed, come from the first
/// issue recorded for them, by their index in the entries read: a failed test's, by its name, and an argument
/// row's, by its function's name, each with the row's arguments as its line prints them. A name no entry waits
/// under any more is removed, so no entry waits when both are empty.
#[derive(Default)]
pub(super) struct IssueWants {
    pub(super) tests: HashMap<String, Vec<usize>>,
    pub(super) rows: HashMap<String, Vec<(usize, String)>>,
}

