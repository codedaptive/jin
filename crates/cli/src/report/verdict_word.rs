//! verdict_word: the word a verdict is shown as, in plain text and JSON alike.
use super::Verdict;

/// The verdict's word: a receipt's verdict by its label (proven, failed, no tests, hung, broken, not available),
/// else disputed or unproven.
pub fn verdict_word(v: Verdict) -> &'static str {
    match v {
        Verdict::Receipt(v) => receipts::verdict_label(v),
        Verdict::Disputed => "disputed",
        Verdict::Unproven => "unproven",
    }
}
