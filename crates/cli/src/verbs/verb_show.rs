//! verb_show: `ccjin show <receipt-id or check>`, one receipt's facts, its whole log or its test names; starts nothing.
use super::show_test_list::TESTS_NOTE;
use super::{
    nothing_answers, seam_answer, show_json, show_not_answering, show_others, show_plain, show_standing, show_test_list,
    show_unmatched, Answer,
};
use crate::args::ShowArgs;
use crate::exit::ExitStatus;
use crate::run_step;
use crate::json::{json_text, JsonValue};
use crate::seam::{Proving, Shown};
use std::path::Path;

type Members = Vec<(String, JsonValue)>;

/// What one view of a found receipt prints: its text, its next step, and whether it found what was asked for here.
struct View {
    plain: String,
    next: String,
    here: bool,
}

/// The receipt `args.target` names through `world`: its facts, or with `--log` its log, or with `--tests` its test
/// names, where this machine has them. A target nothing answers for is a usage error (2), and so is a fresh check given
/// by name, in every view: it names its newest receipt and that receipt's age, and when its receipts disagree the
/// dispute and the disputed tests (`not counted` where the dispute's tests were not counted), and the step is `ccjin
/// run <check>`, the check quoted as one sh word. A check no receipt answers on this machine while one stands elsewhere
/// names that receipt and what differs; a check whose newest receipt here answers nothing (`no tests`, `hung`,
/// `broken`; a `not available` one never counts for the key) names it, its verdict and its reason. Every other found
/// receipt, these two included, exits with its verdict's code (spec s9); a flaky one where flaky does not count exits 7
/// with the step that names the check (an ad hoc check's by its receipt id); a check whose receipts disagree exits 5,
/// with the step that settles it; a check passed here and still owed another platform's proof exits 6, with `ccjin
/// run`'s step that names each owed platform. A log not here exits 0 with the step that gets it, unless the standing
/// gives one; test names not here keep the code the receipt earns, and their step unless the standing gives one. A step
/// that runs a check again is `run_step`'s (an ad hoc check by `--` and its words). No tokens-saved line (spec s16).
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
/// A receipt that stands only elsewhere (`unmatched`) is named with what differs, and this machine's newest receipt
/// whose verdict answers nothing (`not_answering`) with its verdict and reason, each exiting with the receipt's code.
/// Found for a check, it names the platforms still owed a proof and each other named platform's newest receipt: in
/// JSON always (`owed`, `others`), in the facts view when there are any, after the receipt's facts; beside a pass of an
/// undisputed check the owed platforms make the code 6 and the owed step the next step, in every view.
fn found(args: &ShowArgs, shown: &Shown) -> Answer {
    let receipt = &shown.receipt;
    if shown.fresh_age_ms.is_some() {
        let (plain, members, next) = nothing_answers(&args.target, Some(shown));
        return answer(args.json, ExitStatus::Usage, plain, members, &next);
    }
    let shape = match &shown.unmatched {
        Some(mismatch) => Some(show_unmatched(&args.target, receipt, mismatch)),
        None => shown.not_answering.then(|| show_not_answering(&args.target, receipt)),
    };
    if let Some((plain, members, shape_next)) = shape {
        let (status, step) = show_standing(shown);
        return answer(args.json, status, plain, members, &step.unwrap_or(shape_next));
    }
    let mut members = show_json(receipt, shown.folder.is_some(), &shown.numbers);
    let (others, others_json) = show_others(&shown.others);
    if shown.for_check {
        members.push(("for_check".to_string(), JsonValue::Bool(true)));
        members.push(("disputed".to_string(), JsonValue::Bool(shown.disputed)));
        members.push(("owed".to_string(), JsonValue::Arr(shown.owed.iter().cloned().map(JsonValue::Str).collect())));
        members.push(("others".to_string(), others_json));
    }
    let view = if args.log {
        log_view(shown, &mut members)
    } else if args.tests {
        tests_view(shown, &mut members)
    } else {
        let mut plain = show_plain(receipt, shown.folder.as_deref(), &shown.numbers);
        if shown.for_check && !shown.owed.is_empty() {
            plain.push_str(&format!("owed     {}\n", shown.owed.join(", ")));
        }
        plain.push_str(&others);
        View { plain, next: format!("the whole output: ccjin show {} --log", receipt.id), here: true }
    };
    let (status, step) = show_standing(shown);
    // A log not here answers 0 with the step that gets it (spec s6, the ccjin show row), unless the standing gives a
    // step of its own.
    let status = if !view.here && args.log && step.is_none() { ExitStatus::Proven } else { status };
    let next = step.unwrap_or(view.next);
    answer(args.json, status, view.plain, members, &next)
}

/// The receipt's whole log where this machine kept it, else why it is not here and `run_step`'s step with `--fresh`.
fn log_view(shown: &Shown, members: &mut Members) -> View {
    let receipt = &shown.receipt;
    let Some(bytes) = &shown.log else {
        members.push(("log_text".to_string(), JsonValue::Null));
        let plain = format!(
            "ccjin: the log of receipt {} is not on this machine: a log stays in the store of the machine that ran the \
             check\n",
            receipt.id
        );
        let next = format!("run it here to keep its log: {}", run_step(&receipt.check.id, &shown.adhoc, &["--fresh"]));
        return View { plain, next, here: false };
    };
    let mut plain = String::from_utf8_lossy(bytes).into_owned();
    members.push(("log_text".to_string(), JsonValue::Str(plain.clone())));
    if !plain.ends_with('\n') {
        plain.push('\n');
    }
    View { plain, next: format!("the receipt's facts: ccjin show {}", receipt.id), here: true }
}

/// The receipt's test names, each failing one marked, where they are here (its shared test list, else its results
/// in the store), else why not, with the step that runs its check again with `--fresh` (`run_step`).
fn tests_view(shown: &Shown, members: &mut Members) -> View {
    let receipt = &shown.receipt;
    let note = ("tests_note".to_string(), JsonValue::Str(TESTS_NOTE.to_string()));
    let Some(names) = &shown.tests else {
        members.extend([("test_names".to_string(), JsonValue::Null), note]);
        let plain = format!(
            "ccjin: the names of receipt {}'s tests are not here: they are kept in validation/jin/ with a shared \
             receipt\n",
            receipt.id
        );
        let next = format!("run it here to list them: {}", run_step(&receipt.check.id, &shown.adhoc, &["--fresh"]));
        return View { plain, next, here: false };
    };
    let listed = JsonValue::Arr(names.iter().map(|n| JsonValue::Str(n.clone())).collect());
    members.extend([("test_names".to_string(), listed), note]);
    let plain = show_test_list(names, &receipt.tests.failures);
    View { plain, next: format!("the receipt's facts: ccjin show {}", receipt.id), here: true }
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
