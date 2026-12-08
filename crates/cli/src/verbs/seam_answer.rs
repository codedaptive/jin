//! seam_answer: the answer when the seam could not give a verb its checks.
use super::{answer_from_report, Answer};
use crate::exit::ExitStatus;
use crate::json::{json_text, JsonValue};
use crate::report::{render_json, render_plain, Problem, Report};
use crate::seam::SeamError;

type Members = Vec<(String, JsonValue)>;

/// The answer for `e` stopping `verb`. A program ccjin needs that is not installed is "could not finish" (3), never a
/// pass and not a usage error; a program ccjin ran that failed is a broken run (5); no repository, a jj workspace
/// that is not colocated (next: a colocated jj folder or a git checkout), a commit that does not resolve, no check
/// file in the repository, nothing for `ccjin reproduce` to run again and a check file
/// `ccjin init` could not propose (next: write jin.toml by hand) are usage errors (2), as are the paths the selected
/// checks take in that the folder left out (all of them at once, a wholly left-out folder named once; next: the one
/// fix for them all, spec s7, s8) and the
/// check files' problems, which are answered as a report of them. Receipt files `ccjin checks` could not read on disk,
/// and for `ccjin proven` a receipt the commit read reports as unreadable (`ReceiptFileError::Io`, which no commit
/// read produces yet), are answered as a report of them too, but with 5 (could not finish; next: make every one of
/// them readable, or for proven find the damaged objects and restore them). A commit with no check file has nothing
/// to prove, so it is unproven (6, spec s12).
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
        SeamError::LeftOut { paths, fix } => left_out(paths, fix),
        SeamError::NoCheckFileAt(c) => (
            ExitStatus::Unproven,
            format!("commit {c} has no jin.toml: nothing to prove"),
            "add a jin.toml, then: ccjin run".to_string(),
            vec![member("error", "no check file")],
        ),
        SeamError::Problems(p) => {
            return answer_from_report(&Report { verb, problems: p.clone(), ..Report::default() }, json)
        }
        SeamError::Unreadable(p) => return unreadable_answer(p, verb, json),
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

/// The report of `problems` (receipt files `verb` could not read) with exit 5, its next step naming every one of them:
/// for `proven`, receipts the commit read reports as unreadable (`ReceiptFileError::Io`, which no commit read produces
/// yet), whose damaged objects git fsck finds and which are restored from elsewhere (no permission change brings a
/// blob back); for any other verb, files on disk to make readable. It does not go through `answer_from_report`, whose
/// exit for any problem is 2.
fn unreadable_answer(problems: &[Problem], verb: &'static str, json: bool) -> Answer {
    let files = problems.iter().map(|p| p.file.as_str()).collect::<Vec<_>>().join(", ");
    let next = if verb == "proven" {
        format!(
            "{files} cannot be read from the commit: find the damaged objects with git fsck and restore them (for \
             example from the remote), then run ccjin proven again"
        )
    } else {
        format!(
            "{files} cannot be read: make {} readable, then run ccjin {verb} again",
            if problems.len() == 1 { "it" } else { "them" }
        )
    };
    let r = Report { verb, problems: problems.to_vec(), ..Report::default() };
    let code = ExitStatus::Broke as u8;
    let stdout = if json { render_json(&r, code, &next, None) } else { render_plain(&r, &next) };
    Answer { stdout, code, ..Answer::default() }
}

/// A usage error (2) saying `what`, with `next` as its next step; its JSON `error` is `what`.
fn usage(what: String, next: &str) -> (ExitStatus, String, String, Members) {
    let error = vec![member("error", &what)];
    (ExitStatus::Usage, what, next.to_string(), error)
}

/// A usage error (2) naming every left-out entry in `paths` (a path, or a folder named once) with the ids of the checks
/// taking it in, `fix` its next step; its JSON carries `paths` and `checks_by_path` (each entry's ids, in the entries'
/// order).
fn left_out(paths: &[(String, Vec<String>)], fix: &str) -> (ExitStatus, String, String, Members) {
    let strings = |items: &[String]| JsonValue::Arr(items.iter().cloned().map(JsonValue::Str).collect());
    let names: Vec<String> = paths.iter().map(|(path, _)| path.clone()).collect();
    let listed: Vec<String> = paths.iter().map(|(path, ids)| format!("{path} ({})", ids.join(", "))).collect();
    let what = format!(
        "this folder left out paths the selected checks take in, so a run without them would fail for the wrong \
         reason: {}",
        listed.join(", ")
    );
    let by_path = paths.iter().map(|(path, ids)| (path.clone(), strings(ids))).collect();
    let error = vec![
        member("error", "not checked out"),
        ("paths".to_string(), strings(&names)),
        ("checks_by_path".to_string(), JsonValue::Obj(by_path)),
    ];
    (ExitStatus::Usage, what, fix.to_string(), error)
}

fn member(key: &str, value: &str) -> (String, JsonValue) {
    (key.to_string(), JsonValue::Str(value.to_string()))
}
