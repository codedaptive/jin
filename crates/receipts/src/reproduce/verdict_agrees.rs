use crate::receipt::Verdict;

/// Whether a second run's verdict reproduces the first: the same verdict, and only for `proven` or `failed`.
/// Spec s14 defines reproduction for those two alone, so any other first verdict never agrees.
pub fn verdict_agrees(first: Verdict, second: Verdict) -> bool {
    matches!(first, Verdict::Proven | Verdict::Failed) && second == first
}
