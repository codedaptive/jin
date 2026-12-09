use crate::receipt::Verdict;

/// Whether a second run's verdict reproduces the first. Flaky counts as a pass on reproduce (spec s14), so proven
/// and flaky agree with each other, failed agrees only with failed, and no other verdict agrees.
pub fn verdict_agrees(first: Verdict, second: Verdict) -> bool {
    matches!(
        (first, second),
        (Verdict::Proven | Verdict::Flaky, Verdict::Proven | Verdict::Flaky) | (Verdict::Failed, Verdict::Failed)
    )
}
