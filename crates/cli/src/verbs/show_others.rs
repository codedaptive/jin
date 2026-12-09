//! show_others: the other named platforms' newest receipts beside the one `ccjin show <check>` shows.
use crate::json::JsonValue;
use receipts::{verdict_label, Answer};

/// Each other platform the check names with its newest receipt, as judged (`Standing.others`, in the order named):
/// one text line each, `other    <platform>  <verdict>  receipt <id>`, and the JSON array of
/// `{"platform", "verdict", "receipt"}` objects, empty when there are none.
pub(crate) fn show_others(others: &[Answer]) -> (String, JsonValue) {
    let text = others
        .iter()
        .map(|other| {
            let receipt = &other.receipt;
            format!("other    {}  {}  receipt {}\n", receipt.platform, verdict_label(receipt.outcome.verdict), receipt.id)
        })
        .collect();
    let json = others
        .iter()
        .map(|other| {
            let receipt = &other.receipt;
            JsonValue::Obj(vec![
                ("platform".to_string(), JsonValue::Str(receipt.platform.clone())),
                ("verdict".to_string(), JsonValue::Str(verdict_label(receipt.outcome.verdict).to_string())),
                ("receipt".to_string(), JsonValue::Str(receipt.id.clone())),
            ])
        })
        .collect();
    (text, JsonValue::Arr(json))
}
