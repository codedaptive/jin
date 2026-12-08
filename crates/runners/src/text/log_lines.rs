//! `LogLines`: one pass over a `RunLog`'s lines.
//!
//! No sibling unit tests: its reading is `log_lines_next.rs`, proved through `RunLog::lines` and
//! `RunLog::plain_lines`.

use std::cell::OnceCell;
use std::io::BufRead;

use super::plain_split::PlainSplit;

/// One pass over a run's log, from its start, one line at a time (`RunLog::lines`, `RunLog::plain_lines`).
pub struct LogLines<'a> {
    /// The log's bytes; `None` once the pass has ended, or when the file could not be opened.
    pub(super) reader: Option<Box<dyn BufRead + 'a>>,
    /// The log's first read error, shared with its `RunLog`.
    pub(super) error: &'a OnceCell<String>,
    /// For a pass without colour (`RunLog::plain_lines`), the stripping and splitting of the log's text so far.
    pub(super) plain: Option<PlainSplit>,
}
