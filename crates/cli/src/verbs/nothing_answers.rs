//! nothing_answers: what `tn show` says when no receipt answers for its target.
use crate::json::{json_count, JsonValue};
use crate::report::age_text;

/// The answer to `tn show <target>` when nothing answers for it: its text without the `next:` line, its JSON members
/// and its next step. `newest` is a fresh check's newest receipt and its age in ms: a fresh check is always run, so
/// that receipt is named as a record with its age and the next step runs the check. `None`: no receipt has that id
/// and none answers for a check of that name.
pub(crate) fn nothing_answers(target: &str, newest: Option<(&str, u64)>) -> (String, Vec<(String, JsonValue)>, String) {
    let error = ("error".to_string(), JsonValue::Str(format!("nothing answers for {target}")));
    let Some((id, age_ms)) = newest else {
        let plain = format!(
            "tn: nothing answers for {target}: no receipt has that id, and no receipt answers for a check of that name \
             on its code here\n"
        );
        return (plain, vec![error], "tn status names each check's receipt".to_string());
    };
    let seconds = age_ms / 1000;
    let plain = format!(
        "tn: nothing answers for {target}: a fresh check is always run; its receipt is a record with an age, not an \
         answer\n"
    );
    let members = vec![
        error,
        ("fresh".to_string(), JsonValue::Bool(true)),
        ("receipt".to_string(), JsonValue::Str(id.to_string())),
        ("age_seconds".to_string(), json_count(seconds)),
    ];
    (plain, members, format!("newest receipt {id}, {} old: tn run {target}", age_text(seconds)))
}
