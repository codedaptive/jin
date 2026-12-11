//! show_not_answering: what `ccjin show <check>` says when this machine's newest receipt on the code answers nothing.
use crate::json::JsonValue;
use crate::shell_quote;
use receipts::{verdict_label, Receipt};

/// The answer to `ccjin show <check>` when `receipt`, this machine's newest on the check's code, has a verdict that
/// answers nothing (`no tests`, `hung`, `broken`; a `not available` one never counts for the key; spec s8: the newest
/// attempt governs, so nothing older answers in its place): its text without the `next:` line, its JSON members and
/// its next step. The text names the receipt, its verdict and its reason, each line of the reason joined by `; `. The
/// members are `error`, `receipt`, `verdict` and `reason` (null when the receipt gives none). The next step runs the
/// check, its id quoted as one sh word.
pub(crate) fn show_not_answering(check: &str, receipt: &Receipt) -> (String, Vec<(String, JsonValue)>, String) {
    let verdict = verdict_label(receipt.outcome.verdict);
    let reason = &receipt.outcome.reason;
    let error = format!("no receipt answers check {check} on this machine");
    let because = if reason.is_empty() { String::new() } else { format!(": {}", reason.replace('\n', "; ")) };
    let plain = format!("ccjin: {error}: its newest receipt {} ({verdict}) answers nothing{because}\n", receipt.id);
    let members = vec![
        ("error".to_string(), JsonValue::Str(error)),
        ("receipt".to_string(), JsonValue::Str(receipt.id.clone())),
        ("verdict".to_string(), JsonValue::Str(verdict.to_string())),
        ("reason".to_string(), if reason.is_empty() { JsonValue::Null } else { JsonValue::Str(reason.clone()) }),
    ];
    (plain, members, format!("ccjin run {}", shell_quote(check)))
}
