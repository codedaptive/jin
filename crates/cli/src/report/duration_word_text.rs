//! duration_word_text: a duration word as its receipt text.
use receipts::DurationWord;

/// The word as a receipt writes it: `measured`, `pending`, `not_observed`, `not_applicable` or `invalid_order`.
pub fn duration_word_text(word: DurationWord) -> &'static str {
    match word {
        DurationWord::Measured => "measured",
        DurationWord::Pending => "pending",
        DurationWord::NotObserved => "not_observed",
        DurationWord::NotApplicable => "not_applicable",
        DurationWord::InvalidOrder => "invalid_order",
    }
}
