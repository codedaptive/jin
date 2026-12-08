//! `impl Iterator for TranscriptLines`: the next line of a go run's transcript.
//!
//! No sibling unit tests: proved through `transcript` by `transcript_tests.rs`.

use super::parse_event::parse_event;
use super::transcript_lines::TranscriptLines;

impl Iterator for TranscriptLines<'_> {
    type Item = String;

    /// The next line of the transcript's text without colour: exactly `strip_colour(&text).lines()`, where `text`
    /// is what each log line gives, joined: an event its `Output` (none, part of a line, or several lines), any
    /// other line itself and a newline.
    fn next(&mut self) -> Option<String> {
        let raw = &mut self.raw;
        self.plain.next_line(|| {
            raw.next().map(|line| match parse_event(&line) {
                Some(event) => event.output.unwrap_or_default(),
                None => line + "\n",
            })
        })
    }
}
