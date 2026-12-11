//! counted_runs: which of a call's runs the tokens-saved line counts, by the credit ledger (spec s16).
use super::RunCount;

/// The most checks one call counts, as Gortex counts at most 8 files per call (the Gortex mission, "Every tool: the
/// tokens-saved line").
const MAX_COUNTED: usize = 8;

/// The counts this call may credit, in order: each count `claim` accepts for `place` (the session name, or the
/// working folder where no session is set; the caller decides), the first `MAX_COUNTED` of them. Once the cap is
/// reached `claim` is not asked again, so the rest stay uncredited for a later call. Kept counts are returned
/// unchanged, so the baseline stays their raw output.
pub fn counted_runs(place: &str, counts: &[RunCount], claim: &mut dyn FnMut(&str, &RunCount) -> bool) -> Vec<RunCount> {
    let mut kept = Vec::new();
    for count in counts {
        if kept.len() == MAX_COUNTED {
            break;
        }
        if claim(place, count) {
            kept.push(count.clone());
        }
    }
    kept
}
