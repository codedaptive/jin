use super::is_separator;

/// Words that mark a name as holding a secret, matched in any case anywhere in the name.
const SECRET_NAMES: [&str; 8] = ["token", "secret", "password", "passwd", "api_key", "apikey", "access_key", "auth"];

/// Where the value starts when `text` is `name=value` or `name: value` and the name holds a secret word: the byte
/// just after the separator. The separator is the first `=` or lone `:` (a `::` path separator is not one, so
/// `tests::auth::login` is no assignment); the name before it has no whitespace. The value may be empty.
pub(super) fn secret_value_start(text: &str) -> Option<usize> {
    let separator = (0..text.len()).find(|&at| is_separator(text.as_bytes(), at))?;
    let name = text[..separator].to_ascii_lowercase();
    let secret = !name.contains(char::is_whitespace) && SECRET_NAMES.iter().any(|word| name.contains(word));
    secret.then_some(separator + 1)
}
