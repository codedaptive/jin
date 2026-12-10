//! seam_answer: the answer when the seam could not give a verb its checks.
use super::{answer_from_report, no_check_file_reply::no_check_file_reply, Answer};
use crate::exit::ExitStatus;
use crate::json::{json_text, JsonValue};
use crate::proof::not_receipt_fix;
use crate::report::{render_json, render_plain, Problem, Report, LISTING_FIX};
use crate::seam::SeamError;

type Members = Vec<(String, JsonValue)>;

/// The answer for `e` stopping `verb`. A program ccjin needs that is not installed is "could not finish" (3), never a
/// pass and not a usage error; a program ccjin ran that failed is a broken run (5); no repository, a jj workspace that
/// is not colocated (next: a colocated jj folder or a git checkout), a commit that does not resolve, no tracked check
/// file (next: git add each one it names, from the folder ccjin ran in), nothing for `ccjin reproduce` to run again and
/// a check file `ccjin init` could not propose (next: write jin.toml by hand) are usage errors (2), as are the paths
/// the selected checks take in that the folder left out (all at once, a left-out folder named once; next: the one fix,
/// spec s7, s8) and the check files' problems, answered as a report of them. Files a verb could not read on disk, check
/// files it cannot tell left out from deleted, and for `ccjin proven` a receipt the commit read reports as unreadable
/// (`ReceiptFileError::Io`, which no commit read produces yet), are answered so too, but with 5 (could not finish;
/// next: make them all readable, make the listing work, or for proven find the damaged objects and restore them); files
/// that are not receipts in a check's folder are too, with 6 (spec s7). A commit with no check file is unproven (6,
/// spec s12), `NoCheckFileAtReceipt` too. Text ends with a `next: ` line; JSON is one object with `exit`, `next`.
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
        SeamError::NoCheckFile { untracked, ran_in } => {
            let (what, next, error) = no_check_file_reply(untracked, ran_in);
            (ExitStatus::Usage, what, next, error)
        }
        SeamError::CannotReproduce { what, fix } => usage(what.clone(), fix),
        SeamError::NoProposal(what) => usage(format!("no jin.toml proposed: {what}"), "write jin.toml by hand"),
        SeamError::LeftOut { paths, fix } => left_out(paths, fix),
        SeamError::NoCheckFileAt(c) | SeamError::NoCheckFileAtReceipt(c) => (
            ExitStatus::Unproven,
            format!("commit {c} has no jin.toml: nothing to prove"),
            "add a jin.toml, then: ccjin run".to_string(),
            vec![member("error", "no check file")],
        ),
        SeamError::Problems(p) => {
            return answer_from_report(&Report { verb, problems: p.clone(), ..Report::default() }, json)
        }
        SeamError::Unreadable(p) => return problems_answer(p, verb, json, ExitStatus::Broke),
        SeamError::NotReceipts(p) => return problems_answer(p, verb, json, ExitStatus::Unproven),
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

/// The report of `problems` exiting `status`, not through `answer_from_report`, whose exit for any problem is 2. With
/// 6 they are files that are not receipts, and the next step is `not_receipt_fix` of them. Otherwise they are files
/// `verb` could not read (5), and the next step names every one: for `proven`, receipts the commit read reports as
/// unreadable (`ReceiptFileError::Io`, which no commit read produces yet), whose damaged objects git fsck finds and
/// which are restored from elsewhere (no permission change brings a blob back); for any other verb, `not_read_next`.
fn problems_answer(problems: &[Problem], verb: &'static str, json: bool, status: ExitStatus) -> Answer {
    let next = match status {
        ExitStatus::Unproven => not_receipt_fix(&problems.iter().map(|p| p.file.clone()).collect::<Vec<_>>()),
        _ if verb == "proven" => format!(
            "{} cannot be read from the commit: find the damaged objects with git fsck and restore them (for \
             example from the remote), then run ccjin proven again",
            files(&problems.iter().collect::<Vec<_>>())
        ),
        _ => not_read_next(problems, verb),
    };
    let r = Report { verb, problems: problems.to_vec(), ..Report::default() };
    let code = status as u8;
    let stdout = if json { render_json(&r, code, &next, None) } else { render_plain(&r, &next) };
    Answer { stdout, code, ..Answer::default() }
}

/// The next step for files on disk `verb` could not read: those whose fix is `LISTING_FIX` (check files not on disk
/// whose folder's absent paths cannot be listed) are told left out from deleted once the listing works, the others
/// are made readable; the parts present are joined by "; ", others first, then `verb` is run again.
fn not_read_next(problems: &[Problem], verb: &str) -> String {
    let (listing, unread): (Vec<&Problem>, Vec<&Problem>) = problems.iter().partition(|p| p.fix == LISTING_FIX);
    let mut parts = Vec::new();
    if !unread.is_empty() {
        let it = if unread.len() == 1 { "it" } else { "them" };
        parts.push(format!("{} cannot be read: make {it} readable", files(&unread)));
    }
    if !listing.is_empty() {
        parts.push(format!(
            "{} cannot be told left out from deleted: make the listing work (in a jj folder, where jj runs)",
            files(&listing)
        ));
    }
    format!("{}, then run ccjin {verb} again", parts.join("; "))
}

/// The files of `problems`, joined by ", ".
fn files(problems: &[&Problem]) -> String {
    problems.iter().map(|p| p.file.as_str()).collect::<Vec<_>>().join(", ")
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
