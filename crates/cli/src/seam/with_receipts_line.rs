//! with_receipts_line: a .gitattributes text with the line that keeps receipts out of diffs and out of text merges.
use super::GitattributesLine;

/// The line `ccjin init` writes: git shows no diff for the receipts under validation/jin/ and never merges two
/// receipts' text into one file.
const LINE: &str = "validation/jin/** -diff merge=binary";

/// The earlier line, which `ccjin init` replaces with `LINE`.
const OLD: &str = "validation/jin/** -diff";

/// `text` (the .gitattributes text, `None` when there is no file) with `validation/jin/** -diff merge=binary` in it,
/// and what was done; `None` when a line already equals it. A line is compared with only a trailing '\r' removed, so
/// a line with more or less on it (`validation/jin/** -diff -merge`, a leading space) is a different line. The first
/// line equal to `validation/jin/** -diff` is replaced in place, keeping its own '\r', and every other byte is kept
/// (`Replaced`). With no such line the line is added last, after a newline when the text does not end in one, and
/// the answer ends with a newline (`Added`).
pub(crate) fn with_receipts_line(text: Option<&str>) -> Option<(String, GitattributesLine)> {
    let text = text.unwrap_or("");
    if text.split('\n').any(|line| bare(line) == LINE) {
        return None;
    }
    let mut start = 0;
    for line in text.split('\n') {
        if bare(line) == OLD {
            let rest = &text[start + OLD.len()..];
            return Some((format!("{}{LINE}{rest}", &text[..start]), GitattributesLine::Replaced));
        }
        start += line.len() + 1;
    }
    let gap = if text.is_empty() || text.ends_with('\n') { "" } else { "\n" };
    Some((format!("{text}{gap}{LINE}\n"), GitattributesLine::Added))
}

/// `line` with one trailing '\r' removed.
fn bare(line: &str) -> &str {
    line.strip_suffix('\r').unwrap_or(line)
}
