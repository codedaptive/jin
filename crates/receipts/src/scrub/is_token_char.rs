/// A character a key or token can be written with: ASCII letters and digits and `+ / _ = -` (base64, base64url
/// and the separators token formats use).
pub(super) fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "+/_=-".contains(c)
}
