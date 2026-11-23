//! seam_answer: the answer when the seam could not give a verb its checks.
use super::{answer_from_report, Answer};
use crate::exit::ExitStatus;
use crate::json::{json_text, JsonValue};
use crate::report::Report;
use crate::seam::SeamError;

type Members = Vec<(String, JsonValue)>;

/// The answer for `e` stopping `verb`. A program tn needs that is not installed is "could not finish" (3), never a
/// pass and not a usage error; a program tn ran that failed is a broken run (5); no repository, a commit that does not
/// resolve, no check file in the repository, nothing for `tn reproduce` to run again and a check file `tn init` could
/// not propose (next: write tensile.toml by hand) are usage errors (2), as are
/// the check files' problems, which are answered as a report of them. A commit with no check file has nothing to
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
        SeamError::NotGitRepo => usage("not a git repository".to_string(), "run tn inside a git repository"),
        SeamError::CommitUnresolved(c) => {
            usage(format!("commit {c} does not resolve"), "name a commit that resolves: git log")
        }
        SeamError::NoCheckFile => {
            usage("no tensile.toml here".to_string(), "add a tensile.toml, or run one command: tn run -- <command>")
        }
        SeamError::CannotReproduce { what, fix } => usage(what.clone(), fix),
        SeamError::NoProposal(what) => usage(format!("no tensile.toml proposed: {what}"), "write tensile.toml by hand"),
        SeamError::NoCheckFileAt(c) => (
            ExitStatus::Unproven,
            format!("commit {c} has no tensile.toml: nothing to prove"),
            "add a tensile.toml, then: tn run".to_string(),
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
        format!("tn: {what}\nnext: {next}\n")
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
