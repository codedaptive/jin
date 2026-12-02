//! `install_reply`: the answer of `ccjin install` or `ccjin uninstall` from its lines, paths, exit and next step.

use std::path::PathBuf;

use crate::exit::ExitStatus;
use crate::json::{json_text, JsonValue};
use crate::verbs::Answer;

/// Everything on stdout, exiting with `status`. Plain: each of `lines`, then `next: <next>` last. With `json`: one
/// JSON object on one line, `{"verb":<verb>,"lines":[...],<key>:[each of paths],"exit":N,"next":<next>}`.
pub(crate) fn install_reply(
    verb: &str,
    json: bool,
    lines: &[String],
    key: &str,
    paths: &[PathBuf],
    status: ExitStatus,
    next: &str,
) -> Answer {
    let code = status as u8;
    if !json {
        let stdout = lines.iter().map(|line| format!("{line}\n")).collect::<String>() + &format!("next: {next}\n");
        return Answer { stdout, code, ..Answer::default() };
    }
    let strs = |items: Vec<String>| JsonValue::Arr(items.into_iter().map(JsonValue::Str).collect());
    let object = JsonValue::Obj(vec![
        ("verb".to_string(), JsonValue::Str(verb.to_string())),
        ("lines".to_string(), strs(lines.to_vec())),
        (key.to_string(), strs(paths.iter().map(|path| path.display().to_string()).collect())),
        ("exit".to_string(), JsonValue::Int(i64::from(code))),
        ("next".to_string(), JsonValue::Str(next.to_string())),
    ]);
    Answer { stdout: format!("{}\n", json_text(&object)), code, ..Answer::default() }
}
