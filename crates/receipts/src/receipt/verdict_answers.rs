use super::Verdict;

/// Whether a receipt with this verdict can answer a run: only `proven`, `failed` and `flaky` do (spec s8, s9).
pub fn verdict_answers(verdict: Verdict) -> bool {
    matches!(verdict, Verdict::Proven | Verdict::Failed | Verdict::Flaky)
}
