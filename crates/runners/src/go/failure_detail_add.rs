//! `FailureDetail::add`: one more line a failed go test printed.
//!
//! No sibling unit tests: proved by `failure_detail_tests.rs`.

use super::failure_detail::FailureDetail;

impl FailureDetail {
    /// Reads the next line, trimmed. A `=== ` or `--- ` frame line is skipped. The first line which is
    /// `<name>.go:<digits>: <message>` (what `t.Error` and `t.Fatal` print) is kept as the place `<name>.go:<digits>`
    /// and that message; the first line starting `panic: ` is kept as the text after it. A panic's stack lines
    /// (`\t/path/x_test.go:3 +0x34`) have no `: ` after the line number, so they are not places. Once a place is
    /// kept, no later line can change the answer, so the rest are not read.
    pub(crate) fn add(&mut self, line: &str) {
        if self.place.is_some() {
            return;
        }
        let line = line.trim();
        if line.starts_with("=== ") || line.starts_with("--- ") {
            return;
        }
        if let Some((place, message)) = place_line(line) {
            self.place = Some((place.to_string(), message.to_string()));
        } else if self.panic.is_none() {
            self.panic = line.strip_prefix("panic: ").map(str::to_string);
        }
    }
}

/// `(place, message)` of a trimmed `<name>.go:<digits>: <message>` line, the name holding no whitespace.
fn place_line(line: &str) -> Option<(&str, &str)> {
    let (file, after) = line.split_once(".go:")?;
    let digits = after.find(|c: char| !c.is_ascii_digit())?;
    let message = after[digits..].strip_prefix(": ")?;
    let named = !file.is_empty() && !file.contains(char::is_whitespace);
    (named && digits > 0).then_some((&line[..file.len() + 4 + digits], message))
}
