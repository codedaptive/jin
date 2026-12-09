use super::transcript_lines::TranscriptLines;
use crate::text::{PlainSplit, RunLog};

/// What `go test` would have printed without `-json`, line by line, read in one pass over the log's lines: each line
/// `parse_event` reads gives its `Output` text (an event with none gives nothing), and every other line, such as the
/// compiler's errors a build prints beside the events, is kept as it is. Colour is stripped from that text as one
/// stream, as `strip_colour` strips it whole, so a colour escape decoded from an event's `\u001b` goes too. The build
/// errors, broken phrases and plain reader then read the same lines whatever flags the check gave `go test`.
pub(crate) fn transcript<'a>(log: &'a RunLog<'_>) -> TranscriptLines<'a> {
    TranscriptLines { raw: log.lines(), plain: PlainSplit::default() }
}
