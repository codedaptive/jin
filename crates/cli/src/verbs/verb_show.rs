//! verb_show: `tn show <receipt-id>`, one receipt's facts or its whole log; starts nothing.
use super::{seam_answer, show_json, show_plain, Answer};
use crate::args::ShowArgs;
use crate::exit::ExitStatus;
use crate::json::{json_text, JsonValue};
use crate::seam::{Proving, Shown};
use std::path::Path;

type Members = Vec<(String, JsonValue)>;

/// The receipt `args.receipt` through `world`: its facts, or with `--log` its log where this machine kept one. An id
/// no receipt has is a usage error (2). No saving: the tokens-saved line is `tn run`'s alone (spec s16).
pub fn verb_show(args: &ShowArgs, world: &dyn Proving, folder: &Path) -> Answer {
    match world.show(folder, args) {
        Err(e) => seam_answer(&e, "show", args.json),
        Ok(None) => {
            let id = &args.receipt;
            answer(
                args.json,
                ExitStatus::Usage,
                format!("tn: no receipt {id} in validation/tensile/ or the store\n"),
                vec![("error".to_string(), JsonValue::Str(format!("no receipt {id}")))],
                "tn status names each check's receipt",
            )
        }
        Ok(Some(shown)) => found(args, &shown),
    }
}

/// The answer for a receipt that was found: its facts, its log, or why its log is not here. Each exits 0, since the
/// receipt answered; its verdict is in the facts.
fn found(args: &ShowArgs, shown: &Shown) -> Answer {
    let receipt = &shown.receipt;
    let mut members = show_json(receipt, shown.shared);
    if !args.log {
        let next = format!("the whole output: tn show {} --log", receipt.id);
        return answer(args.json, ExitStatus::Proven, show_plain(receipt, shown.shared), members, &next);
    }
    match &shown.log {
        Some(bytes) => {
            let mut text = String::from_utf8_lossy(bytes).into_owned();
            members.push(("log_text".to_string(), JsonValue::Str(text.clone())));
            if !text.ends_with('\n') {
                text.push('\n');
            }
            answer(args.json, ExitStatus::Proven, text, members, &format!("the receipt's facts: tn show {}", receipt.id))
        }
        None => {
            members.push(("log_text".to_string(), JsonValue::Null));
            let plain = format!(
                "tn: the log of receipt {} is not on this machine: a log stays in the store of the machine that ran \
                 the check\n",
                receipt.id
            );
            let next = format!("run it here to keep its log: tn run {} --fresh", receipt.check.id);
            answer(args.json, ExitStatus::Proven, plain, members, &next)
        }
    }
}

/// Text is `plain` then the `next:` line; JSON is one object: verb, `members`, exit, next.
fn answer(json: bool, status: ExitStatus, plain: String, members: Members, next: &str) -> Answer {
    let code = status as u8;
    let stdout = if json {
        let mut all = vec![("verb".to_string(), JsonValue::Str("show".to_string()))];
        all.extend(members);
        all.push(("exit".to_string(), JsonValue::Int(i64::from(code))));
        all.push(("next".to_string(), JsonValue::Str(next.to_string())));
        format!("{}\n", json_text(&JsonValue::Obj(all)))
    } else {
        format!("{plain}next: {next}\n")
    };
    Answer { stdout, code, ..Answer::default() }
}
