use super::{tokens_for_chars, wall_union_ms, RunCount, Savings};

/// The saving of one call: the raw output of every counted run (B) against `output_chars` of what ccjin printed (X).
pub fn savings_from(counts: &[RunCount], output_chars: u64) -> Savings {
    let runs_made: u64 = counts.iter().map(|c| u64::from(c.ran)).sum();
    let runs_answered: u64 = counts.iter().map(|c| u64::from(!c.ran)).sum();
    let baseline_chars = counts.iter().map(|c| c.chars).sum();
    let baseline_tokens = tokens_for_chars(baseline_chars);
    let output_tokens = tokens_for_chars(output_chars);
    let tokens_saved = baseline_tokens.saturating_sub(output_tokens);
    Savings {
        runs: runs_made + runs_answered,
        runs_made,
        runs_answered,
        baseline_chars,
        output_chars,
        baseline_tokens,
        output_tokens,
        tokens_saved,
        percent: (tokens_saved * 100).checked_div(baseline_tokens).unwrap_or(0),
        seconds_saved: answered_wall_union(counts),
    }
}

/// Whole seconds covered by the answered counts' measured walls, each `[started_ms, started_ms + wall * 1000]` in
/// milliseconds: runs that overlapped or touched count once. Rounded once over the union, half up, so per-run rounding errors do not add up.
fn answered_wall_union(counts: &[RunCount]) -> u64 {
    let spans: Vec<(u64, f64)> =
        counts.iter().filter(|c| !c.ran).filter_map(|c| c.wall_seconds.map(|w| (c.started_ms, w))).collect();
    // `as` is the one conversion from a float to an integer; it saturates, so no total overflows it.
    (wall_union_ms(&spans) / 1000.0).round() as u64
}
