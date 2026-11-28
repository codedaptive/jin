use super::duration_word_text;
use receipts::DurationWord as W;

#[test]
fn duration_word_text_is_the_receipt_text() {
    let rows = [
        (W::Measured, "measured"),
        (W::Pending, "pending"),
        (W::NotObserved, "not_observed"),
        (W::NotApplicable, "not_applicable"),
        (W::InvalidOrder, "invalid_order"),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter(|(word, text)| duration_word_text(*word) != *text)
        .map(|(word, text)| format!("{word:?}: got {:?}, expected {text:?}", duration_word_text(word)))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
