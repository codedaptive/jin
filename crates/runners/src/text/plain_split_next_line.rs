//! `impl PlainSplit`: the next line of text given in pieces, without colour.
//!
//! No sibling unit tests: proved through `RunLog::plain_lines` by `run_log_plain_lines_tests.rs` and through go's
//! `transcript` by `transcript_tests.rs`.

use super::plain_split::PlainSplit;

impl PlainSplit {
    /// The next of the lines `strip_colour(&whole).lines()` gives, where `whole` is every piece `next_piece` gives,
    /// joined: the pieces are stripped as one stream, so a sequence that runs on across a newline or from one piece
    /// into the next swallows what it would in the whole text, and the lines around it join. A line ends at a
    /// stripped `\n`, a `\r` just before it removed; text left at the end with no newline is the last line. Each
    /// character of a piece is read once.
    pub(crate) fn next_line(&mut self, mut next_piece: impl FnMut() -> Option<String>) -> Option<String> {
        loop {
            for c in self.piece[self.read..].chars() {
                self.read += c.len_utf8();
                self.stripper.push(c, &mut self.line);
                // A push ends with any newline it adds, so a stripped `\n` is always last in `line`.
                if self.line.ends_with('\n') {
                    self.line.pop();
                    if self.line.ends_with('\r') {
                        self.line.pop();
                    }
                    return Some(std::mem::take(&mut self.line));
                }
            }
            match next_piece() {
                Some(piece) => {
                    self.piece = piece;
                    self.read = 0;
                }
                None => {
                    self.stripper.finish(&mut self.line);
                    return (!self.line.is_empty()).then(|| std::mem::take(&mut self.line));
                }
            }
        }
    }
}
