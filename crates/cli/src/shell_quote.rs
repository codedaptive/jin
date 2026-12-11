//! shell_quote: a text written as one sh word, so a command in a reply works pasted into sh.

/// `text` as one sh word. Bare when it is non-empty and every character is an ASCII letter, an ASCII digit or one of
/// `_ - . / + , : @ % =`, none of which sh treats specially inside a word. Otherwise in single quotes, inside which sh
/// reads every character as itself except `'`, so each `'` is written `'\''` (close, an escaped quote, reopen). The
/// empty string is `''`. A newline or other control character is quoted like any other, so the word spans lines.
pub(crate) fn shell_quote(text: &str) -> String {
    let bare = |c: char| c.is_ascii_alphanumeric() || "_-./+,:@%=".contains(c);
    if !text.is_empty() && text.chars().all(bare) {
        return text.to_string();
    }
    format!("'{}'", text.replace('\'', r"'\''"))
}
