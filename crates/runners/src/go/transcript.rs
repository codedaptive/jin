use super::parse_event::parse_event;
use crate::text::strip_colour;

/// What `go test` would have printed without `-json`: each line `parse_event` reads gives its `Output` text (an
/// event with none gives nothing), and every other line, such as the compiler's errors a build prints beside the
/// events, is kept as it is with its newline. Colour is stripped from the result, so a colour escape decoded from
/// an event's `\u001b` goes too. The build errors, broken phrases and plain reader then read one text whatever
/// flags the check gave `go test`.
pub(crate) fn transcript(output: &str) -> String {
    let mut text = String::with_capacity(output.len());
    for line in output.split_inclusive('\n') {
        match parse_event(line) {
            Some(event) => text.push_str(event.output.as_deref().unwrap_or_default()),
            None => text.push_str(line),
        }
    }
    strip_colour(&text)
}
