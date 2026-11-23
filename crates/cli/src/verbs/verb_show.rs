//! verb_show: `tn show <receipt-id or check>`, one receipt's facts, its whole log or its test names; starts nothing.
use super::show_test_list::TESTS_NOTE;
use super::{nothing_answers, seam_answer, show_json, show_plain, show_test_list, Answer};
use crate::args::ShowArgs;
use crate::exit::ExitStatus;
use crate::json::{json_text, JsonValue};
use crate::seam::{Proving, Shown};
use receipts::Verdict;
use std::path::Path;

type Members = Vec<(String, JsonValue)>;

/// What one view of a found receipt prints: its text, its next step, and whether it found what was asked for here.
struct View {
    plain: String,
    next: String,
    here: bool,
}

/// The receipt `args.target` names through `world`: its facts, or with `--log` its log, or with `--tests` its test
/// names, where this machine has them. A target nothing answers for is a usage error (2), and so is a fresh check
/// given by name, in every view: it names its newest receipt and that receipt's age, and when its receipts disagree the
/// dispute and the disputed tests, and the step is `tn run <check>`.
/// Every other found receipt, by id or by check, exits with its verdict's code (spec s9); a check whose receipts
/// disagree exits 5, with the step that settles it. A log not here exits 0 with the step that gets it, unless the
/// check is disputed; test names not here keep their next step and the verdict's code.
/// No saving: the tokens-saved line is `tn run`'s alone (spec s16).
pub fn verb_show(args: &ShowArgs, world: &dyn Proving, folder: &Path) -> Answer {
    match world.show(folder, args) {
        Err(e) => seam_answer(&e, "show", args.json),
        Ok(None) => {
            let (plain, members, next) = nothing_answers(&args.target, None);
            answer(args.json, ExitStatus::Usage, plain, members, &next)
        }
        Ok(Some(shown)) => found(args, &shown),
    }
}

/// The answer for a receipt that was found, in the view `args` asks for; a fresh check's record answers nothing (2).
/// Found for a check, it names the platforms still owed a proof: in JSON always, in the facts view when there are
/// any; they leave the exit code as it is.
fn found(args: &ShowArgs, shown: &Shown) -> Answer {
    let receipt = &shown.receipt;
    if shown.fresh_age_ms.is_some() {
        let (plain, members, next) = nothing_answers(&args.target, Some(shown));
        return answer(args.json, ExitStatus::Usage, plain, members, &next);
    }
    let mut members = show_json(receipt, shown.shared);
    if shown.for_check {
        members.push(("for_check".to_string(), JsonValue::Bool(true)));
        members.push(("disputed".to_string(), JsonValue::Bool(shown.disputed)));
        members.push(("owed".to_string(), JsonValue::Arr(shown.owed.iter().cloned().map(JsonValue::Str).collect())));
    }
    let view = if args.log {
        log_view(shown, &mut members)
    } else if args.tests {
        tests_view(shown, &mut members)
    } else {
        let mut plain = show_plain(receipt, shown.shared);
        if shown.for_check && !shown.owed.is_empty() {
            plain.push_str(&format!("owed     {}\n", shown.owed.join(", ")));
        }
        View { plain, next: format!("the whole output: tn show {} --log", receipt.id), here: true }
    };
    // Only a log not here overrides the verdict's code with 0 (ruling 7); a disputed check is never answered as
    // proven, even then.
    let status = if !view.here && args.log && !shown.disputed { ExitStatus::Proven } else { status_of(shown) };
    let next = if shown.disputed {
        format!("receipts disagree on this code: tn run {} --fresh settles it", receipt.check.id)
    } else {
        view.next
    };
    answer(args.json, status, view.plain, members, &next)
}

/// The receipt's whole log where this machine kept it, else why it is not here.
fn log_view(shown: &Shown, members: &mut Members) -> View {
    let receipt = &shown.receipt;
    let Some(bytes) = &shown.log else {
        members.push(("log_text".to_string(), JsonValue::Null));
        let plain = format!(
            "tn: the log of receipt {} is not on this machine: a log stays in the store of the machine that ran the \
             check\n",
            receipt.id
        );
        let next = format!("run it here to keep its log: tn run {} --fresh", receipt.check.id);
        return View { plain, next, here: false };
    };
    let mut plain = String::from_utf8_lossy(bytes).into_owned();
    members.push(("log_text".to_string(), JsonValue::Str(plain.clone())));
    if !plain.ends_with('\n') {
        plain.push('\n');
    }
    View { plain, next: format!("the receipt's facts: tn show {}", receipt.id), here: true }
}

/// The receipt's test names, each failing one marked, where they are here (its shared test list, else its results
/// in the store), else why not.
fn tests_view(shown: &Shown, members: &mut Members) -> View {
    let receipt = &shown.receipt;
    let note = ("tests_note".to_string(), JsonValue::Str(TESTS_NOTE.to_string()));
    let Some(names) = &shown.tests else {
        members.extend([("test_names".to_string(), JsonValue::Null), note]);
        let plain = format!(
            "tn: the names of receipt {}'s tests are not here: they are kept in validation/tensile/ with a shared \
             receipt\n",
            receipt.id
        );
        let next = format!("run it here to list them: tn run {} --fresh", receipt.check.id);
        return View { plain, next, here: false };
    };
    let listed = JsonValue::Arr(names.iter().map(|n| JsonValue::Str(n.clone())).collect());
    members.extend([("test_names".to_string(), listed), note]);
    let plain = show_test_list(names, &receipt.tests.failures);
    View { plain, next: format!("the receipt's facts: tn show {}", receipt.id), here: true }
}

/// The code the receipt's verdict earns (spec s9), by id or by check; 5 when the check's receipts disagree, which is
/// only ever so by check.
fn status_of(shown: &Shown) -> ExitStatus {
    if shown.disputed {
        return ExitStatus::Broke;
    }
    match shown.receipt.outcome.verdict {
        Verdict::Proven => ExitStatus::Proven,
        Verdict::Failed => ExitStatus::Failed,
        Verdict::Hung | Verdict::Broken => ExitStatus::Broke,
        Verdict::NotAvailable => ExitStatus::NotAvailable,
        Verdict::NoTests => ExitStatus::NoTests,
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
