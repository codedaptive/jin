/// Whether the tokens-saved line prints for this call (spec s16): `CCJIN_TOKENS_SAVED` (`var`) decides first, `1` on
/// and `0` off, any other value counting as unset; then the config file's `savings_line` (`file`); then on in a
/// session (`CODETEAM_SESSION` set and not empty); else off.
pub fn savings_line_on(file: Option<bool>, var: Option<&str>, session: Option<&str>) -> bool {
    match var {
        Some("1") => true,
        Some("0") => false,
        _ => file.unwrap_or_else(|| session.is_some_and(|s| !s.is_empty())),
    }
}
