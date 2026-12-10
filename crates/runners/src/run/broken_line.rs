//! `broken_line`: the line of a run's log that says the run broke, or why the log could not be read (spec s9, s10).

use super::reader::Reader;
use crate::broken::find_broken;
use crate::go::{go_broken, transcript};
use crate::text::RunLog;

/// The first line of `log`, colour stripped and trimmed, that says the run broke, read as `reader`'s runner reads
/// one: for go, `go_broken` over the log's `transcript` (go's phrases, except on a line `module_absent` reads as the
/// code's fault, and its failed module fetches and `git ls-remote` lookups), so a `-json` run's line is the text go
/// printed, not its event; for every other reader, `find_broken` with its runner's `broken_phrases` (none for a
/// `command` check). Both also find the check's `broken_when` phrases and the full-disk lines. With no such line, a log
/// that could not be read gives `could not read the run's log: <error>`; `None` when the log holds no such line and was
/// read whole.
pub(crate) fn broken_line(reader: Reader, broken_when: &[String], log: &RunLog<'_>) -> Option<String> {
    let line = match reader {
        Reader::Go => go_broken(transcript(log), broken_when),
        _ => find_broken(log.plain_lines(), reader.runner().map_or(&[][..], |r| r.broken_phrases), broken_when),
    };
    line.or_else(|| log.error().map(|error| format!("could not read the run's log: {error}")))
}
