//! `RunLog::file`: a log read from its file.
//!
//! No sibling unit tests: it reads a real file, which a unit test may not. It is proved by `tests/run_check`, whose
//! runs `read_exited` reads through it, and its memory by `tests/validation/run_log_memory.rs`.

use std::cell::OnceCell;
use std::path::Path;

use super::log_source::LogSource;
use super::run_log::RunLog;

impl<'a> RunLog<'a> {
    /// The log in the file at `path`. Nothing is read until a pass starts; a file that cannot be opened ends that
    /// pass at once, its error kept for `error`.
    pub fn file(path: &'a Path) -> Self {
        RunLog { source: LogSource::File(path), error: OnceCell::new() }
    }
}
