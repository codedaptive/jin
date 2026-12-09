use crate::savings::{Stats, StatsTotals};

/// `ccjin stats`'s plain answer for `stats` over the window starting at `since`: the totals, the answered checks
/// with no measured wall when there are any, one line per repository, then the next step (spec s16).
pub(crate) fn stats_plain(stats: &Stats, since: &str) -> String {
    if !stats.recorded {
        return "no record of ccjin run on this machine yet: each ccjin run adds one line to runs.jsonl, unless \
                stats = false in ~/.config/ccjin/config.toml\nnext: ccjin run\n"
            .to_owned();
    }
    let mut out = format!("ccjin run on this machine since {since}: {}\n", facts(&stats.total));
    if stats.total.answered_unmeasured > 0 {
        out += &format!("  {} answered with no measured wall: counted, not timed\n", stats.total.answered_unmeasured);
    }
    for (name, totals) in &stats.repositories {
        out += &format!("  {name}: {}\n", facts(totals));
    }
    out + "next: ccjin run\n"
}

fn facts(t: &StatsTotals) -> String {
    format!(
        "{} calls, {} checks run, {} answered from a receipt ({}% answered), {} s running, {} s saved",
        t.calls, t.checks_run, t.checks_answered, t.share_answered, t.seconds_running, t.seconds_saved
    )
}
