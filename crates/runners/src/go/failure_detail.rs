/// The place and message of a failed go test, from the lines it printed. The first line which, trimmed, is
/// `<name>.go:<digits>: <message>` (what `t.Error` and `t.Fatal` print) gives the place `<name>.go:<digits>` and
/// that message; else the first line starting `panic: ` gives no place and the text after `panic: `; else
/// neither. `=== ` and `--- ` frame lines are skipped. A panic's stack lines (`\t/path/x_test.go:3 +0x34`) have no
/// `: ` after the line number, so they are not places.
pub(crate) fn failure_detail(lines: &[&str]) -> (Option<String>, Option<String>) {
    let said: Vec<&str> =
        lines.iter().map(|line| line.trim()).filter(|line| !line.starts_with("=== ") && !line.starts_with("--- ")).collect();
    if let Some((place, message)) = said.iter().find_map(|line| place_line(line)) {
        return (Some(place.to_string()), Some(message.to_string()));
    }
    let panic = said.iter().find_map(|line| line.strip_prefix("panic: "));
    (None, panic.map(str::to_string))
}

/// `(place, message)` of a trimmed `<name>.go:<digits>: <message>` line, the name holding no whitespace.
fn place_line(line: &str) -> Option<(&str, &str)> {
    let (file, after) = line.split_once(".go:")?;
    let digits = after.find(|c: char| !c.is_ascii_digit())?;
    let message = after[digits..].strip_prefix(": ")?;
    let named = !file.is_empty() && !file.contains(char::is_whitespace);
    (named && digits > 0).then_some((&line[..file.len() + 4 + digits], message))
}
