//! `RunLog`: a run's log, read one line at a time.
//!
//! No sibling unit tests: it holds no logic. Its reading is proved by `run_log_lines_tests.rs` and
//! `run_log_plain_lines_tests.rs`.

use std::cell::OnceCell;

use super::log_source::LogSource;

/// A run's log, read again from its start on each pass (`lines`, `plain_lines`), so what a reader holds is one line,
/// never the whole log: a run's log can be hundreds of megabytes. It is a file (`RunLog::file`, as a run leaves it)
/// or text given whole (`RunLog::text`). The first read that failed is kept for `error`.
pub struct RunLog<'a> {
    pub(super) source: LogSource<'a>,
    pub(super) error: OnceCell<String>,
}
