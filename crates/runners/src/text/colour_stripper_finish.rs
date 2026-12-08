//! `impl ColourStripper`: the end of the text, with an ESC still held kept as text.
//!
//! No sibling unit tests: proved through `strip_colour` by `strip_colour_tests.rs` (an ESC as the text's last
//! character) and through `RunLog::plain_lines` by `run_log_plain_lines_tests.rs` (an ESC at a line's end and at the
//! log's end).

use super::colour_state::ColourState as State;
use super::colour_stripper::ColourStripper;

const ESC: char = '\u{1b}';

impl ColourStripper {
    /// Ends the text: an ESC still held, the text's last character, is kept as text. The stripper starts again.
    pub(super) fn finish(&mut self, out: &mut String) {
        if let State::Escape = self.state {
            out.push(ESC);
        }
        self.state = State::Text;
    }
}
