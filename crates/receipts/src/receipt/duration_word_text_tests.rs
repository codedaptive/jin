use super::{duration_word_text, DurationWord};

#[test]
fn each_duration_word_has_its_spec_text() {
    let rows = [
        (DurationWord::Measured, "measured"),
        (DurationWord::Pending, "pending"),
        (DurationWord::NotObserved, "not_observed"),
        (DurationWord::NotApplicable, "not_applicable"),
        (DurationWord::InvalidOrder, "invalid_order"),
    ];
    for (word, text) in rows {
        assert_eq!(duration_word_text(word), text, "{word:?}");
    }
}
