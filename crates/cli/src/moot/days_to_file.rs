//! days_to_file: the days whose summary a call files (spec s16, "The trend").
use super::moot_day_line;
use crate::savings::unix_from_rfc3339;
use serde_json::Value;

const DAY: u64 = 86_400;
/// How many days before today a call looks back for days not yet filed.
const DAYS_BACK: u64 = 7;

/// The starts (unix seconds, each a multiple of a day) of the 7 UTC days before the day holding `now_unix`, oldest
/// first, that the record of runs `log` holds at least one line for with `top` == `top` and a readable `time` inside
/// that day, and whose `moot_day_line` is not a line of moot-days (`filed`). A line that does not parse is skipped.
pub fn days_to_file(log: &str, top: &str, filed: &str, now_unix: u64) -> Vec<u64> {
    let times: Vec<u64> = log
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line["top"].as_str() == Some(top))
        .filter_map(|line| line["time"].as_str().and_then(unix_from_rfc3339))
        .collect();
    let today = now_unix / DAY * DAY;
    (1..=DAYS_BACK)
        .rev()
        .filter_map(|back| today.checked_sub(back * DAY))
        .filter(|start| times.iter().any(|time| (*start..start + DAY).contains(time)))
        .filter(|start| !filed.lines().any(|line| line == moot_day_line(*start, top)))
        .collect()
}
