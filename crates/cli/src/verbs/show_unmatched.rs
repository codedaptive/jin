//! show_unmatched: what `ccjin show <check>` says when no receipt answers on this machine but one stands elsewhere.
use crate::json::JsonValue;
use crate::report::mismatch_text;
use crate::shell_quote;
use receipts::{verdict_label, Mismatch, Receipt};

/// The answer to `ccjin show <check>` when nothing answers on this machine's platform and tools but `receipt` stands
/// for the check's code elsewhere (spec s6, s8: the reply names it, its verdict whatever that is, and what differs):
/// its text without the `next:` line, its JSON members and its next step. The members are `error`, `receipt`,
/// `verdict`, `differs` (`platform` or `tool`), for a tool `tool`, then `recorded` and `current` (null where this
/// machine has no version of that tool). The next step's commands carry `check` quoted as one sh word.
pub(crate) fn show_unmatched(
    check: &str,
    receipt: &Receipt,
    mismatch: &Mismatch,
) -> (String, Vec<(String, JsonValue)>, String) {
    let verdict = verdict_label(receipt.outcome.verdict);
    let text = |s: &str| JsonValue::Str(s.to_string());
    let mut members = match mismatch {
        Mismatch::Platform { recorded, current } => {
            vec![("differs", text("platform")), ("recorded", text(recorded)), ("current", text(current))]
        }
        Mismatch::Tool { name, recorded, current } => vec![
            ("differs", text("tool")),
            ("tool", text(name)),
            ("recorded", text(recorded)),
            ("current", current.as_deref().map_or(JsonValue::Null, text)),
        ],
    };
    let error = format!("no receipt answers check {check} on this machine");
    let plain = format!("ccjin: {error}: receipt {} ({verdict}) {}\n", receipt.id, mismatch_text(mismatch));
    members.splice(0..0, [("error", text(&error)), ("receipt", text(&receipt.id)), ("verdict", text(verdict))]);
    let members = members.into_iter().map(|(key, value)| (key.to_string(), value)).collect();
    let quoted = shell_quote(check);
    (plain, members, format!("ccjin run {quoted}, or to see it: ccjin show {quoted} --anywhere"))
}
