//! `RunLog::text`: a log given as text.
//!
//! No sibling unit tests: it holds no logic. It is proved by `run_log_lines_tests.rs`, which reads text through it.

use std::cell::OnceCell;

use super::log_source::LogSource;
use super::run_log::RunLog;

impl<'a> RunLog<'a> {
    /// The log `text`, already whole in memory (a unit test's output, or a log its caller has read). Read through
    /// the same line reader as a file, so it gives the same lines.
    pub fn text(text: &'a str) -> Self {
        RunLog { source: LogSource::Text(text), error: OnceCell::new() }
    }
}
