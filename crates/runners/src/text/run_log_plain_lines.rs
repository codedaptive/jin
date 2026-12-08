//! `RunLog::plain_lines`: a pass over a run's log, line by line, without colour.

use super::log_lines::LogLines;
use super::plain_split::PlainSplit;
use super::run_log::RunLog;

impl RunLog<'_> {
    /// The lines of the whole log's text without its terminal escape sequences: exactly `strip_colour(&text).lines()`
    /// for the log's `text`, read a line at a time. A sequence still open at a line's end carries on into the next
    /// lines, as it does in the whole text, so an operating system command (ESC `]`) that spans a newline joins the
    /// lines around it, and one that never ends swallows the rest of the log.
    pub fn plain_lines(&self) -> LogLines<'_> {
        LogLines { plain: Some(PlainSplit::default()), ..self.lines() }
    }
}
