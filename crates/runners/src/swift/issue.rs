//! `Issue`: one issue Swift Testing recorded.
//!
//! No sibling unit tests: it holds no logic. Its reading (`issue_line.rs`) is proved by `read_tests_tests.rs`
//! through `read_tests`.

/// One issue Swift Testing recorded: the test, the arguments of the row it was in (`None` outside a row), and
/// where and why.
pub(super) struct Issue<'a> {
    pub(super) name: String,
    pub(super) args: Option<&'a str>,
    pub(super) place: &'a str,
    pub(super) message: &'a str,
}
