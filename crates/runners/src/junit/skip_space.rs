/// The byte offset of the first character at or after `pos` in `text` that is not XML white space (space, tab,
/// carriage return, line feed); `text.len()` when there is none.
pub(crate) fn skip_space(text: &str, pos: usize) -> usize {
    let rest = &text[pos..];
    pos + rest.len() - rest.trim_start_matches([' ', '\t', '\r', '\n']).len()
}
