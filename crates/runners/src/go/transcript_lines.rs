//! `TranscriptLines`: one pass over a go run's transcript (`transcript`).
//!
//! No sibling unit tests: its reading is `transcript_lines_next.rs`, proved through `transcript` by
//! `transcript_tests.rs`.

use crate::text::{LogLines, PlainSplit};

/// One pass over a go run's transcript, a line at a time: the log's lines it has not read yet, and the stripping
/// and splitting of the text read from them. An event's `Output` can hold part of a line, several lines or a
/// sequence left open, so the split holds that text until it is read; nothing more of the log is held.
pub(crate) struct TranscriptLines<'a> {
    pub(super) raw: LogLines<'a>,
    pub(super) plain: PlainSplit,
}
