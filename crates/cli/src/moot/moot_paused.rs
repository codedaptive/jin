//! moot_paused: whether a filing that passed its limit has paused MOOT-aware mode (spec s16).
use crate::savings::unix_from_rfc3339;

/// True when the last non-empty line of moot-paused (`text`; None: no file) is an RFC 3339 UTC time after
/// `now_unix`. The file holds one pause's end per line, appended, so the last line is the newest. A line that does
/// not read pauses nothing.
pub fn moot_paused(text: Option<&str>, now_unix: u64) -> bool {
    text.and_then(|t| t.lines().map(str::trim).rfind(|l| !l.is_empty()))
        .and_then(unix_from_rfc3339)
        .is_some_and(|end| end > now_unix)
}
