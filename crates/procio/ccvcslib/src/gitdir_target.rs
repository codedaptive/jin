//! `gitdir_target`: the target a `.git` pointer file names.

/// The fork's `text.match(/^gitdir:\s*(.+)$/m)?.[1]?.trim()` (4fdda779 src/extraction/index.ts:510, :913): the first
/// line starting `gitdir:`; after it, whitespace is skipped, line ends included, and the rest of the line that follows
/// is the target, trimmed. `None` when no line starts `gitdir:` or only whitespace follows it, where the fork's match
/// is empty or missing and it returns null. Lines and whitespace are JavaScript's, which Rust's differ from.
pub(crate) fn gitdir_target(text: &str) -> Option<&str> {
    let after_prefix = line_starts(text).find_map(|start| text[start..].strip_prefix("gitdir:"))?;
    let rest = after_prefix.trim_start_matches(is_js_whitespace);
    let line = rest.find(is_line_terminator).map_or(rest, |end| &rest[..end]);
    let target = line.trim_matches(is_js_whitespace);
    (!target.is_empty()).then_some(target)
}

/// Where `^` matches under the `m` flag: the start of the text and just after each line terminator.
fn line_starts(text: &str) -> impl Iterator<Item = usize> + '_ {
    let after_terminators = text.char_indices().filter(|&(_, c)| is_line_terminator(c)).map(|(i, c)| i + c.len_utf8());
    std::iter::once(0).chain(after_terminators)
}

/// JavaScript's line terminators, which end `.` and mark `^` and `$`.
fn is_line_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// JavaScript's whitespace for `\s` and `trim`: the line terminators, the Unicode space separators and the byte order
/// mark, but not U+0085, which Rust's `char::is_whitespace` counts.
fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\t' | '\u{000b}'
            | '\u{000c}'
            | ' '
            | '\u{00a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    ) || is_line_terminator(c)
}
