//! moot_day_line: one line of moot-days, the record of the days filed (spec s16, "The trend").
use crate::savings::utc_rfc3339;

/// The line marking the UTC day starting at `day_start_unix` filed for the repository whose top folder is `top` (as
/// runs.jsonl's `top` holds it): `YYYY-MM-DD`, a tab, `top`, without a newline.
pub fn moot_day_line(day_start_unix: u64, top: &str) -> String {
    format!("{}\t{top}", &utc_rfc3339(day_start_unix)[..10])
}
