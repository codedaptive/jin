//! no_check_file_at_reply: `ccjin reproduce <receipt>` at a commit with no check file while HEAD holds one: next
//! step `--at HEAD`.
use super::Answer;
use crate::exit::ExitStatus;
use crate::json::{json_text, JsonValue};

/// The answer when the commit `commit` that `receipt` was taken at has no jin.toml and HEAD's tree holds one: nothing
/// to prove at `commit`, so unproven (6), and the next step reproduces the receipt at HEAD instead (spec s14, `--at`).
/// Text ends with a `next: ` line; JSON is one object with the members `seam_answer` gives a commit with no check file.
pub(super) fn no_check_file_at_reply(commit: &str, receipt: &str, json: bool) -> Answer {
    let code = ExitStatus::Unproven as u8;
    let next = format!("ccjin reproduce {receipt} --at HEAD");
    let stdout = if json {
        let s = |t: &str| JsonValue::Str(t.to_string());
        let members = vec![
            ("verb".to_string(), s("reproduce")),
            ("error".to_string(), s("no check file")),
            ("exit".to_string(), JsonValue::Int(i64::from(code))),
            ("next".to_string(), s(&next)),
        ];
        format!("{}\n", json_text(&JsonValue::Obj(members)))
    } else {
        format!("ccjin: commit {commit} has no jin.toml: nothing to prove\nnext: {next}\n")
    };
    Answer { stdout, code, ..Answer::default() }
}
