use crate::ending_line::ending_line;
use crate::kept_line::kept_line;

pub fn kept_lines(text: &str, kept: bool) -> String {
    let first = text.lines().next().unwrap_or_default();
    if !ending_line(first) {
        return text.to_owned();
    }
    kept_line(first, kept) + &text[first.len()..]
}
