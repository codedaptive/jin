//! verdict_word: the word a verdict is shown as, in plain text and JSON alike.
use super::Verdict;

/// The verdict's word: proven, failed, no tests, hung, broken, not available, unproven.
pub fn verdict_word(v: Verdict) -> &'static str {
    match v {
        Verdict::Proven => "proven",
        Verdict::Failed => "failed",
        Verdict::NoTests => "no tests",
        Verdict::Hung => "hung",
        Verdict::Broken => "broken",
        Verdict::NotAvailable => "not available",
        Verdict::Unproven => "unproven",
    }
}
