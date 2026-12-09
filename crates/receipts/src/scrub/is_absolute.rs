use super::PATH_STOPS;

/// Whether `rest` starts with an absolute path: `/` followed by a character that is not whitespace or a
/// `PATH_STOPS` character, `~/`, or an ASCII letter then `:\` (a drive such as `C:\`).
pub(super) fn is_absolute(rest: &str) -> bool {
    let mut chars = rest.chars();
    match (chars.next(), chars.next(), chars.next()) {
        (Some('/'), Some(next), _) => !next.is_whitespace() && !PATH_STOPS.contains(next),
        (Some('~'), Some('/'), _) => true,
        (Some(drive), Some(':'), Some('\\')) => drive.is_ascii_alphabetic(),
        _ => false,
    }
}
