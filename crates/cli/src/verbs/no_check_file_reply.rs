//! no_check_file_reply: what a verb says when no jin.toml is tracked.
use crate::json::JsonValue;
use crate::{path_from_folder, shell_path};

/// The `what`, the `next` and the JSON error members when no jin.toml is tracked. With no `untracked` check file
/// there is none to read: add one, or run one command. Otherwise each untracked one is named from the repository's
/// top, in the caller's order, in the text and in the JSON `paths`, with `git add` of them all as the next step, since
/// ccjin reads only tracked check files; that `git add` writes each path from `ran_in`, the folder ccjin ran in
/// ('/'-separated from the top, "" at the top), as one sh word (`shell_path`), so it works pasted there.
pub(super) fn no_check_file_reply(untracked: &[String], ran_in: &str) -> (String, String, Vec<(String, JsonValue)>) {
    if untracked.is_empty() {
        let what = "no jin.toml here".to_string();
        return (
            what.clone(),
            "add a jin.toml, or run one command: ccjin run -- <command>".to_string(),
            vec![("error".to_string(), JsonValue::Str(what))],
        );
    }
    let what = format!(
        "{} {} not tracked, so ccjin does not read {}",
        untracked.join(", "),
        if untracked.len() == 1 { "is" } else { "are" },
        if untracked.len() == 1 { "it" } else { "them" }
    );
    let next = format!(
        "git add {}, then: ccjin checks",
        untracked.iter().map(|path| shell_path(&path_from_folder(path, ran_in))).collect::<Vec<_>>().join(" ")
    );
    let error = vec![
        ("error".to_string(), JsonValue::Str("not tracked".to_string())),
        ("paths".to_string(), JsonValue::Arr(untracked.iter().cloned().map(JsonValue::Str).collect())),
    ];
    (what, next, error)
}
