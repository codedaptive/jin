use crate::text::RunLog;

/// Every count of every pytest stats line in a pytest run's log, read line by line without colour, as (count,
/// word) in output order. A stats line is pytest's last line of a session, `=` padding allowed (none with `-q`):
/// counts joined by `, ` and then `in <seconds>s`, with pytest's `(0:01:01)` after a long run: `===== 1 failed,
/// 1 passed, 1 skipped in 0.04s =====` gives (1, failed), (1, passed), (1, skipped). `no tests ran in 0.02s` holds
/// no count. A run that calls pytest twice has two stats lines, and both lines' counts are given.
pub(crate) fn stats_counts(log: &RunLog<'_>) -> Vec<(u64, String)> {
    log.plain_lines().filter_map(|line| line_counts(&line)).flatten().collect()
}

/// The counts of one stats line, or None when the line is not one.
fn line_counts(line: &str) -> Option<Vec<(u64, String)>> {
    let (counts, time) = line.trim().trim_matches('=').trim().rsplit_once(" in ")?;
    let seconds = time.split_whitespace().next()?.strip_suffix('s')?;
    seconds.parse::<f64>().ok()?;
    counts
        .split(", ")
        .map(|item| {
            let (count, word) = item.split_once(' ')?;
            Some((count.parse().ok()?, word.to_string()))
        })
        .collect()
}
