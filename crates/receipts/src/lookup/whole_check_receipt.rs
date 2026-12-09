use crate::receipt::Verdict;

use super::{flaky_counts, Answer, CheckRules, Narrowing, Standing};

/// The receipt the whole check stands on across its named platforms (spec s8, s9, s12), in the order of the exits
/// 1, 7, 6, 0: the latest-started (`time.started_ms`, then id) `failed` receipt among this machine's and the others
/// that take part; else, when a `flaky` verdict does not count for the check (`flaky_counts`), the latest-started
/// `flaky` one among them; else this machine's, unless it is a pass (`proven`, or `flaky` where flaky counts) while a
/// named platform is owed (`missing_platforms` not empty); else none.
///
/// This machine's receipt (`standing.receipt`) takes part when it counts, or when it is a `flaky` one not counting
/// for want of `flaky_ok` (`standing.answer` holds it). An entry of `standing.others` takes part only when its
/// platform has no receipt in `standing.dispute` (a disputing platform settles nothing, spec s8) and it passes the age
/// rule this machine's receipt passes: the check is not `fresh` (`rules.fresh`), or `narrowing.max_age_ms` covers its
/// age at `narrowing.now_ms`. Without `here` (`others` empty) only `standing.receipt` takes part. `proven --here`
/// takes the check's receipt from it (`proof_at_commit_with`); the answer stays this machine's (`standing.answer`).
pub fn whole_check_receipt<'a>(
    standing: &'a Standing,
    rules: &CheckRules,
    narrowing: &Narrowing,
) -> Option<&'a Answer> {
    let flaky = flaky_counts(rules, narrowing);
    let kept_by_flaky_ok =
        standing.answer.as_ref().is_some_and(|answer| answer.receipt.outcome.verdict == Verdict::Flaky);
    let own = standing.receipt.as_ref().filter(|_| standing.counts || kept_by_flaky_ok);
    let others = standing.others.iter().filter(|other| {
        let platform = &other.receipt.platform;
        let disputes = standing.dispute.as_ref().is_some_and(|dispute| {
            dispute.receipts.iter().any(|receipt| &receipt.platform == platform)
        });
        let age = narrowing.now_ms.saturating_sub(other.receipt.time.started_ms);
        !disputes && (!rules.fresh || narrowing.max_age_ms.is_some_and(|most| age <= most))
    });
    let taking_part: Vec<&Answer> = own.into_iter().chain(others).collect();
    latest(&taking_part, Verdict::Failed)
        .or_else(|| latest(&taking_part, Verdict::Flaky).filter(|_| !flaky))
        .or_else(|| {
            // A `flaky` own receipt reaches here only where flaky counts, so it is a pass like `proven`.
            own.filter(|stood| {
                !matches!(stood.receipt.outcome.verdict, Verdict::Proven | Verdict::Flaky)
                    || standing.missing_platforms.is_empty()
            })
        })
}

/// The latest-started receipt of `verdict` in `answers`.
fn latest<'a>(answers: &[&'a Answer], verdict: Verdict) -> Option<&'a Answer> {
    answers
        .iter()
        .copied()
        .filter(|stood| stood.receipt.outcome.verdict == verdict)
        .max_by_key(|stood| (stood.receipt.time.started_ms, &stood.receipt.id))
}
