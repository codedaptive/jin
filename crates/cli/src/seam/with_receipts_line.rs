//! with_receipts_line: a .gitattributes text with the line that keeps receipts out of diffs.

/// The line `ccjin init` adds: git shows no diff for the receipts under validation/jin/.
const LINE: &str = "validation/jin/** -diff";

/// `text` (the .gitattributes text, `None` when there is no file) with `validation/jin/** -diff` added as its
/// last line, or `None` when a line already equals it. A line is compared with only a trailing '\r' removed, so a
/// line with more on it (`validation/jin/** -diff -merge`) is a different line. Text that does not end in a
/// newline gets one before the added line; the answer ends with a newline.
pub(crate) fn with_receipts_line(text: Option<&str>) -> Option<String> {
    let text = text.unwrap_or("");
    if text.split('\n').any(|line| line.strip_suffix('\r').unwrap_or(line) == LINE) {
        return None;
    }
    let gap = if text.is_empty() || text.ends_with('\n') { "" } else { "\n" };
    Some(format!("{text}{gap}{LINE}\n"))
}
