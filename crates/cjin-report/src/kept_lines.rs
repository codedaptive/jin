use crate::ending_line::ending_line;
use crate::kept_line::kept_line;

pub fn kept_lines(text: &str, kept: bool) -> String {
    if !text.lines().any(ending_line) {
        return text.to_owned();
    }
    text.lines().map(|line| if ending_line(line) { kept_line(line, kept) } else { line.to_owned() })
        .collect::<Vec<_>>().join("\n")
}
