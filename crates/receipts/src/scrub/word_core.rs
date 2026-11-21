use super::is_token_char;

/// The byte range of `word` between its first and last token character: the quotes, brackets, commas and full
/// stops around a token are not part of it. An empty range at the end when the word holds no token character.
pub(super) fn word_core(word: &str) -> (usize, usize) {
    let Some(start) = word.find(is_token_char) else {
        return (word.len(), word.len());
    };
    // Token characters are ASCII, so the last one ends one byte after it starts.
    let end = word.rfind(is_token_char).map_or(start, |last| last + 1);
    (start, end)
}
