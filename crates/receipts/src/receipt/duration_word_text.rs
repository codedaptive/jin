use super::DurationWord;

/// The word spec s7's `time` row writes for a time, the same text its JSON holds:
/// "measured", "pending", "not_observed", "not_applicable" or "invalid_order".
pub fn duration_word_text(word: DurationWord) -> &'static str {
    match word {
        DurationWord::Measured => "measured",
        DurationWord::Pending => "pending",
        DurationWord::NotObserved => "not_observed",
        DurationWord::NotApplicable => "not_applicable",
        DurationWord::InvalidOrder => "invalid_order",
    }
}
