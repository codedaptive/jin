use super::{stats_json, stats_plain, Answer};
use crate::args::StatsArgs;
use crate::savings::{stats_from, utc_rfc3339};

/// The window when `--since` is not given: 7 days, in milliseconds (spec s16).
const SEVEN_DAYS_MS: u64 = 604_800_000;

/// `ccjin stats`: what the record of runs `runs_log` and the savings log `savings_log` say for the window ending at
/// `now_unix`; starts no check.
pub fn verb_stats(args: &StatsArgs, runs_log: Option<&str>, savings_log: Option<&str>, now_unix: u64) -> Answer {
    let start = now_unix.saturating_sub(args.since_ms.unwrap_or(SEVEN_DAYS_MS) / 1000);
    let stats = stats_from(runs_log.unwrap_or(""), savings_log.unwrap_or(""), start, u64::MAX);
    let since = utc_rfc3339(start);
    let stdout = if args.json { stats_json(&stats, &since, 0, "ccjin run") } else { stats_plain(&stats, &since) };
    Answer { stdout, ..Answer::default() }
}
