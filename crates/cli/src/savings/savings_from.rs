use super::{tokens_for_chars, RunCount, Savings};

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
        seconds_saved: counts.iter().filter(|c| !c.ran).map(|c| c.seconds).sum(),
    }
}
