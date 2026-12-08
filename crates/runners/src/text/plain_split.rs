//! `PlainSplit`: text given in pieces, stripped of colour and split into lines as it comes.
//!
//! No sibling unit tests: its reading is `plain_split_next_line.rs`, proved through `RunLog::plain_lines` by
//! `run_log_plain_lines_tests.rs` and through go's `transcript` by `transcript_tests.rs`.

use super::colour_stripper::ColourStripper;

/// Where a pass that strips text and splits it has got to (`RunLog::plain_lines`, go's `transcript`): the piece of
/// text being read and how far into it, the stripper's state, and the stripped text of the line not yet ended.
/// Text skipped inside a sequence is never kept, so what is held is one piece and one stripped line.
#[derive(Default)]
pub(crate) struct PlainSplit {
    pub(super) stripper: ColourStripper,
    pub(super) piece: String,
    pub(super) read: usize,
    pub(super) line: String,
}
