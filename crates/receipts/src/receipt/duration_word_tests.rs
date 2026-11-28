use super::DurationWord;

#[test]
fn each_word_has_its_contract_text() {
    let rows = [
        (DurationWord::Measured, "\"measured\""),
        (DurationWord::Pending, "\"pending\""),
        (DurationWord::NotObserved, "\"not_observed\""),
        (DurationWord::NotApplicable, "\"not_applicable\""),
        (DurationWord::InvalidOrder, "\"invalid_order\""),
    ];
    for (word, text) in rows {
        assert_eq!(serde_json::to_string(&word).unwrap(), text, "{word:?}");
        assert_eq!(serde_json::from_str::<DurationWord>(text).unwrap(), word, "{word:?}");
    }
}
