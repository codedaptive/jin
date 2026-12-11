//! day_summary: the content of one repository's summary of one day (spec s16, "The trend").
use super::verdict_leaders;
use crate::savings::{stats_from, unix_from_rfc3339, utc_rfc3339};
use serde_json::Value;

const DAY: u64 = 86_400;

/// The summary of the UTC day starting at `day_start_unix` over the lines of the record of runs `log` whose `top` is
/// `top` and whose `time` is inside that day, counted as `ccjin stats` counts them (`stats_from` over those lines
/// alone, so a check first answered on an earlier day counts as answered inside this one), one fact a line:
/// the day, the calls, the checks run, the checks answered from a receipt and their share, the seconds running and
/// saved, and the checks with the most `failed`, `flaky` and `broken` verdicts (`verdict_leaders`), or `none`.
pub fn day_summary(log: &str, top: &str, day_start_unix: u64) -> String {
    let until = day_start_unix + DAY;
    let own: String = log
        .lines()
        .filter(|line| {
            serde_json::from_str::<Value>(line).is_ok_and(|v| {
                let time = v["time"].as_str().and_then(unix_from_rfc3339);
                v["top"].as_str() == Some(top) && time.is_some_and(|t| (day_start_unix..until).contains(&t))
            })
        })
        .map(|line| format!("{line}\n"))
        .collect();
    let t = stats_from(&own, "", day_start_unix, until).total;
    let most = |verdict: &str| {
        let leaders = verdict_leaders(&own, top, day_start_unix, until, verdict);
        let named: Vec<String> = leaders.iter().map(|(id, n)| format!("{id} {n}")).collect();
        format!("most {verdict}: {}", if named.is_empty() { "none".to_owned() } else { named.join(", ") })
    };
    [
        format!("day {}", &utc_rfc3339(day_start_unix)[..10]),
        format!("calls {}", t.calls),
        format!("checks run {}", t.checks_run),
        format!("checks answered from a receipt {} ({}%)", t.checks_answered, t.share_answered),
        format!("seconds running {}", t.seconds_running),
        format!("seconds saved {}", t.seconds_saved),
        most("failed"),
        most("flaky"),
        most("broken"),
    ]
    .join("\n")
}
