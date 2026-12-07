//! seam_answer: the answer when the seam could not give a verb its checks.
use super::{answer_from_report, Answer};
use crate::exit::ExitStatus;
use crate::json::{json_text, JsonValue};
use crate::report::Report;
use crate::seam::SeamError;

type Members = Vec<(String, JsonValue)>;

/// The answer for `e` stopping `verb`. A program ccjin needs that is not installed is "could not finish" (3), never a
/// pass and not a usage error; a program ccjin ran that failed is a broken run (5); no repository, a jj workspace
/// that is not colocated (next: a colocated jj folder or a git checkout), a commit that does not resolve, no check
/// file in the repository, nothing for `ccjin reproduce` to run again and a check file
/// `ccjin init` could not propose (next: write jin.toml by hand) are usage errors (2), as are a path a selected check
/// covers that the folder left out (next: its fix, spec s8) and the check files' problems, which are answered as a
/// report of them. A commit with no check file has nothing to
/// prove, so it is unproven (6, spec s12).
/// Text ends with a `next: ` line; JSON is one object with `exit` and `next`.
pub fn seam_answer(e: &SeamError, verb: &'static str, json: bool) -> Answer {
    let (status, what, next, error) = match e {
        SeamError::NotAvailable { tool } => (
            ExitStatus::NotAvailable,
            format!("{verb} cannot finish: {tool} is not installed"),
            format!("install {tool}"),
            vec![member("error", "not available"), member("tool", tool)],
        ),
        SeamError::Broke(reason) => (
            ExitStatus::Broke,
            format!("{verb} cannot finish: {reason}"),
            format!("the run broke: {reason}; run again"),
            vec![member("error", "broken"), member("reason", reason)],
        ),
        SeamError::NotGitRepo => usage("not a git repository".to_string(), "run ccjin inside a git repository"),
        SeamError::NotColocatedJj => {
            usage("not a git repository".to_string(), "run in a colocated jj folder or a git checkout")
        }
        SeamError::CommitUnresolved(c) => {
            usage(format!("commit {c} does not resolve"), "name a commit that resolves: git log")
        }
        SeamError::NoCheckFile => {
            usage("no jin.toml here".to_string(), "add a jin.toml, or run one command: ccjin run -- <command>")
        }
        SeamError::CannotReproduce { what, fix } => usage(what.clone(), fix),
        SeamError::NoProposal(what) => usage(format!("no jin.toml proposed: {what}"), "write jin.toml by hand"),
        SeamError::LeftOut { check, path, fix } => (
            ExitStatus::Usage,
            format!(
                "check {check} covers {path}, which this folder left out: a run without it would fail for the wrong \
                 reason"
            ),
            fix.clone(),
            vec![member("error", "not checked out"), member("check", check), member("path", path)],
        ),
        SeamError::NoCheckFileAt(c) => (
            ExitStatus::Unproven,
            format!("commit {c} has no jin.toml: nothing to prove"),
            "add a jin.toml, then: ccjin run".to_string(),
            vec![member("error", "no check file")],
        ),
        SeamError::Problems(p) => {
            return answer_from_report(&Report { verb, problems: p.clone(), ..Report::default() }, json)
        }
    };
    let code = status as u8;
    let stdout = if json {
        let mut members = vec![member("verb", verb)];
        members.extend(error);
        members.push(("exit".to_string(), JsonValue::Int(i64::from(code))));
        members.push(member("next", &next));
        format!("{}\n", json_text(&JsonValue::Obj(members)))
    } else {
        format!("ccjin: {what}\nnext: {next}\n")
    };
    Answer { stdout, code, ..Answer::default() }
}

/// A usage error (2) saying `what`, with `next` as its next step; its JSON `error` is `what`.
fn usage(what: String, next: &str) -> (ExitStatus, String, String, Members) {
    let error = vec![member("error", &what)];
    (ExitStatus::Usage, what, next.to_string(), error)
}

fn member(key: &str, value: &str) -> (String, JsonValue) {
    (key.to_string(), JsonValue::Str(value.to_string()))
}
