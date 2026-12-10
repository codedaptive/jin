//! `after_position`: the text after a line's leading go position `<file>.go:<line>:<col>: `.

/// The text after `line`'s leading go position `<file>.go:<line>:<col>: `, or None when it has none: line and col all
/// digits, the file ending `.go` (so never empty) and holding no whitespace, so a tab-led line is never a position
/// line.
pub(crate) fn after_position(line: &str) -> Option<&str> {
    let (position, rest) = line.split_once(": ")?;
    let mut parts = position.rsplitn(3, ':');
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let (col, row, file) = (parts.next()?, parts.next()?, parts.next()?);
    (digits(col) && digits(row) && file.ends_with(".go") && !file.contains(char::is_whitespace)).then_some(rest)
}
