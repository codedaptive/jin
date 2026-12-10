//! summary_line: the count of checks by verdict that closes a run's plain answer.
use super::{verdict_word, CheckReport, Verdict};
use receipts::Verdict as R;

/// The verdicts in the order the summary counts them, spec s9's table order: the order `receipts::Verdict` declares,
/// then `Disputed`, then `Unproven`.
const ORDER: [Verdict; 9] = [
    Verdict::Receipt(R::Proven),
    Verdict::Receipt(R::Failed),
    Verdict::Receipt(R::Flaky),
    Verdict::Receipt(R::NoTests),
    Verdict::Receipt(R::Hung),
    Verdict::Receipt(R::Broken),
    Verdict::Receipt(R::NotAvailable),
    Verdict::Disputed,
    Verdict::Unproven,
];

/// `3 checks: 1 proven, 1 failed, 1 not available` (`1 check: ...`): only the verdicts some check has.
pub fn summary_line(checks: &[CheckReport]) -> String {
    let noun = if checks.len() == 1 { "check" } else { "checks" };
    let counts: Vec<String> = ORDER
        .iter()
        .map(|&v| (v, checks.iter().filter(|c| c.verdict == v).count()))
        .filter(|&(_, n)| n > 0)
        .map(|(v, n)| format!("{n} {}", verdict_word(v)))
        .collect();
    format!("{} {noun}: {}", checks.len(), counts.join(", "))
}
