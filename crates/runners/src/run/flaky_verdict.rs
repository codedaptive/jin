//! `flaky_verdict`: a run whose tests all passed in the end, some only after failing, is `flaky` (spec s9, s11).

use receipts::{Outcome, Verdict};

use crate::TestEntry;

/// How many flaky tests the reason names before it counts the rest, so a run with many stays one short line.
const NAMED: usize = 3;

/// `outcome` as `flaky` when it is `proven` and any of `entries` is flaky, its exit code kept and its reason naming
/// the flaky tests in entry order (`flaky: a, b, c and 2 more`: the first three, then how many more). Any other
/// outcome comes back unchanged: a `failed` run stays `failed`, its flaky entries kept as they are.
pub(crate) fn flaky_verdict(outcome: Outcome, entries: &[TestEntry]) -> Outcome {
    let flaky: Vec<&str> = entries.iter().filter(|entry| entry.flaky).map(|entry| entry.name.as_str()).collect();
    if outcome.verdict != Verdict::Proven || flaky.is_empty() {
        return outcome;
    }
    let mut reason = format!("flaky: {}", flaky[..flaky.len().min(NAMED)].join(", "));
    if flaky.len() > NAMED {
        reason.push_str(&format!(" and {} more", flaky.len() - NAMED));
    }
    Outcome { verdict: Verdict::Flaky, reason, ..outcome }
}
