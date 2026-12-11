use std::collections::{BTreeMap, HashSet};

use serde_json::Value;

use super::{repository_name, tokens_saved_from, unix_from_rfc3339, wall_union_ms, Stats, StatsTotals};

/// The stats of the record of runs `runs_log` and the savings log `savings_log` for the window from `since_unix` up
/// to, not including, `until_unix` (spec s16): a line is inside when `since_unix <= time < until_unix`. A line that
/// is not JSON or has no readable `time` is skipped. An answer counts once per (place, check, receipt) over the whole
/// record, at its first line, and only when that line is inside the window; a check with no receipt is neither run
/// nor answer. The tokens saved are `tokens_saved_from`'s; a repository found only in the savings log has zero counts
/// and its tokens.
pub fn stats_from(runs_log: &str, savings_log: &str, since_unix: u64, until_unix: u64) -> Stats {
    let mut seen = HashSet::new();
    let mut recorded = false;
    let mut total = Tally::default();
    let mut repositories: BTreeMap<String, Tally> = BTreeMap::new();
    for (line, time) in runs_log.lines().filter_map(timed_line) {
        recorded = true;
        let Some(tally) = line_tally(&line, (since_unix..until_unix).contains(&time), &mut seen) else { continue };
        total.add(&tally);
        if let Some(top) = line["top"].as_str() {
            repositories.entry(repository_name(top)).or_default().add(&tally);
        }
    }
    let (saved_recorded, tokens_saved, saved_repositories) = tokens_saved_from(savings_log, since_unix, until_unix);
    let mut repositories: BTreeMap<String, StatsTotals> =
        repositories.into_iter().map(|(name, tally)| (name, tally.totals())).collect();
    for (name, tokens) in saved_repositories {
        repositories.entry(name).or_default().tokens_saved = tokens;
    }
    Stats {
        recorded: recorded || saved_recorded,
        total: StatsTotals { tokens_saved, ..total.totals() },
        repositories: repositories.into_iter().collect(),
    }
}

/// The line as JSON with the unix seconds of its `time`; None when either does not read.
fn timed_line(text: &str) -> Option<(Value, u64)> {
    let line: Value = serde_json::from_str(text).ok()?;
    let time = line["time"].as_str().and_then(unix_from_rfc3339)?;
    Some((line, time))
}

/// One line's facts, or None when the line is outside the window. Its answers are entered in `seen` either way, so
/// an answer first seen before the window does not count when it is seen again inside.
fn line_tally(line: &Value, inside: bool, seen: &mut HashSet<(String, String, String)>) -> Option<Tally> {
    let place = line["session"].as_str().filter(|s| !s.is_empty()).or_else(|| line["folder"].as_str()).unwrap_or("");
    let mut tally = Tally { calls: 1, ..Tally::default() };
    let (mut run_spans, mut answer_spans) = (Vec::new(), Vec::new());
    for check in line["checks"].as_array().into_iter().flatten() {
        let Some(receipt) = check["receipt"].as_str() else { continue };
        let span = check["started_ms"].as_u64().zip(check["wall_seconds"].as_f64());
        if check["answered"].as_bool() != Some(true) {
            tally.run += 1;
            run_spans.extend(span);
            continue;
        }
        let id = check["id"].as_str().unwrap_or("");
        let first = seen.insert((place.to_owned(), id.to_owned(), receipt.to_owned()));
        if first && inside {
            tally.answered += 1;
            match span {
                Some(span) => answer_spans.push(span),
                None => tally.unmeasured += 1,
            }
        }
    }
    tally.running_ms = wall_union_ms(&run_spans);
    tally.saved_ms = wall_union_ms(&answer_spans);
    inside.then_some(tally)
}

/// Counts and unrounded milliseconds, summed over lines; rounded only in `totals`.
#[derive(Default)]
struct Tally {
    calls: u64,
    run: u64,
    answered: u64,
    unmeasured: u64,
    running_ms: f64,
    saved_ms: f64,
}

impl Tally {
    fn add(&mut self, other: &Tally) {
        self.calls += other.calls;
        self.run += other.run;
        self.answered += other.answered;
        self.unmeasured += other.unmeasured;
        self.running_ms += other.running_ms;
        self.saved_ms += other.saved_ms;
    }

    fn totals(&self) -> StatsTotals {
        StatsTotals {
            calls: self.calls,
            checks_run: self.run,
            checks_answered: self.answered,
            share_answered: (self.answered * 100).checked_div(self.run + self.answered).unwrap_or(0),
            answered_unmeasured: self.unmeasured,
            seconds_running: whole_seconds(self.running_ms),
            seconds_saved: whole_seconds(self.saved_ms),
            tokens_saved: 0,
        }
    }
}

/// `ms` in whole seconds, half up. `as` is the one conversion from a float to an integer; it saturates.
fn whole_seconds(ms: f64) -> u64 {
    (ms / 1000.0).round() as u64
}
