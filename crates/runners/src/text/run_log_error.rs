//! `RunLog::error`: why the log could not be read.

use super::run_log::RunLog;

impl RunLog<'_> {
    /// The first error a pass over the log met, as its text: the file could not be opened, or a read failed
    /// partway. `None` while every pass so far read the whole log, and always for a log given as text.
    pub fn error(&self) -> Option<&str> {
        self.error.get().map(String::as_str)
    }
}
