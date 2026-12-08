//! `ColourStripper`: where stripping colour from a stream of text has got to.
//!
//! No sibling unit tests: its stepping is `colour_stripper_push.rs`, proved through `strip_colour` by
//! `strip_colour_tests.rs` and through `RunLog::plain_lines` by `run_log_plain_lines_tests.rs`.

use super::colour_state::ColourState;

/// The state `strip_colour`'s rule carries from one character of the text to the next, so text can be stripped a
/// piece at a time and give what stripping it whole gives. The text inside a sequence is skipped, never kept.
#[derive(Default)]
pub(super) struct ColourStripper {
    pub(super) state: ColourState,
}
