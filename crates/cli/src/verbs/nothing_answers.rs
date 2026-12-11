//! nothing_answers: what `ccjin show` says when no receipt answers for its target.
use crate::json::{json_count, member, JsonValue};
use crate::proof::{dispute_not_counted, dispute_reason};
use crate::report::{age_text, disputed_tests_text};
use crate::seam::Shown;
use crate::shell_quote;

/// The answer to `ccjin show <target>` when nothing answers for it: its text without the `next:` line, its JSON members
/// and its next step. `fresh` is a fresh check's record (`fresh_age_ms` set): a fresh check is always run, so its
/// newest receipt is named as a record with its age and the next step runs the check (`target` quoted as one sh
/// word). When that record carries a
/// dispute, a `disputed:` line names the disputed tests (`not counted` when the dispute's tests were not counted,
/// spec s10) and the receipts that disagree (spec s9), and the JSON adds `disputed`, `disputed_tests` and `dispute`;
/// a dispute not counted also adds `tests` as `{"not_counted": true}` after `disputed`, with `disputed_tests` empty,
/// since which tests both passed and failed cannot be known.
/// `None`, or a record with no age: no receipt has that id and none answers for a check of that name.
pub(crate) fn nothing_answers(target: &str, fresh: Option<&Shown>) -> (String, Vec<(String, JsonValue)>, String) {
    let error = ("error".to_string(), JsonValue::Str(format!("nothing answers for {target}")));
    let Some((shown, age_ms)) = fresh.and_then(|s| s.fresh_age_ms.map(|age_ms| (s, age_ms))) else {
        let plain = format!(
            "ccjin: nothing answers for {target}: no receipt has that id, and no receipt answers for a check of that \
             name on its code here\n"
        );
        return (plain, vec![error], "ccjin status names each check's receipt".to_string());
    };
    let id = &shown.receipt.id;
    let seconds = age_ms / 1000;
    let mut plain = format!(
        "ccjin: nothing answers for {target}: a fresh check is always run; its receipt is a record with an age, not \
         an answer\n"
    );
    let mut members = vec![
        error,
        ("fresh".to_string(), JsonValue::Bool(true)),
        ("receipt".to_string(), JsonValue::Str(id.clone())),
        ("age_seconds".to_string(), json_count(seconds)),
    ];
    if let Some(dispute) = &shown.dispute {
        let reason = dispute_reason(dispute);
        members.push(member("disputed", JsonValue::Bool(true)));
        if dispute_not_counted(dispute) {
            plain.push_str(&format!("disputed: not counted  {reason}\n"));
            members.extend([
                member("tests", JsonValue::Obj(vec![member("not_counted", JsonValue::Bool(true))])),
                member("disputed_tests", JsonValue::Arr(vec![])),
            ]);
        } else {
            plain.push_str(&format!("disputed: {}  {reason}\n", disputed_tests_text(&shown.disputed_tests)));
            let tests = shown.disputed_tests.iter().cloned().map(JsonValue::Str).collect();
            members.push(member("disputed_tests", JsonValue::Arr(tests)));
        }
        members.push(member("dispute", JsonValue::Str(reason)));
    }
    (plain, members, format!("newest receipt {id}, {} old: ccjin run {}", age_text(seconds), shell_quote(target)))
}
