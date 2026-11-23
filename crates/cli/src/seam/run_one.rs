//! run_one: one selected check of `tn run`, answered from a receipt or run under the folder's lock (spec s7, s8,
//! s11, s13 `--failed`).
use super::check_base::check_base;
use super::disputed_names::disputed_names;
use super::not_run_by_name::not_run_by_name;
use super::run_locked::run_locked;
use super::run_locked::WAIT_LINE_EVERY;
use super::run_plan::RunPlan;
use super::say_waiting::say_waiting;
use super::with_receipt_parts::with_receipt_parts;
use crate::args::RunArgs;
use crate::proof::{disputed_report, latest_receipt};
use crate::record::{report_from_run, run_count_of};
use crate::report::{CheckReport, Verdict};
use crate::savings::RunCount;
use checks::{Check, CheckFile};
use receipts::{
    answer_for_check, check_definition_hash_with, check_rules_of, dispute_for_check, make_key, DefinitionHash, Receipt,
    ReceiptKey, RunAnswer, RunScope, Store,
};
use std::io::Write;
use std::path::Path;

/// `check`'s report and its share of the saving, for the repository whose top is `top` and its open `store`. Its
/// definition hash is made with `files`, the check files it was read from, so a measure's numbers are in its key.
/// `local` is a run with no check file (`tn run -- <command>`): its report is marked local and its scope is "no
/// check file".
///
/// The covered code is read first; when it cannot be, the check is broken and nothing starts. Only receipts that count
/// for the check (from the platforms it names, any platform when it names none) dispute or answer. When two of one
/// platform dispute on its key (spec s9), the check is disputed, naming the tests they disagree on, and nothing
/// runs or is written, unless the run settles it: a whole run under `--fresh`, or of a check marked `fresh`, runs,
/// and its receipt names the disputed receipts it replaces, oldest first. With `--failed`, the failing tests of the check's latest
/// whole-run receipt of this definition are run, never answered from a receipt; with none on record the check is
/// unproven and nothing runs. When a test asked for by name did not run (a runner that cannot run tests by name, or
/// a name the receipt hid), a proven run is unproven, naming them; any other verdict keeps its own verdict and
/// reason. Otherwise, unless `--fresh`, the check's `fresh` or a run of it on this key that never finished says to
/// run, a counted receipt that answers the key answers the check and nothing starts: for a declared check only one in validation/tensile/ (spec s7: never an
/// answer from the store alone), for a local one one in the store, where its receipts are kept (spec s4); under
/// `--sealed` only a sealed run's receipt answers (spec s8). An answer first removes the older receipts in
/// validation/tensile/ that the newer agreeing one makes redundant (spec s7), under the folder's lock when there may be
/// any; when it cannot, it says so on stderr and the answer stands. Any other case runs under the folder's lock. The
/// report of a check that ran or was answered names the disputed receipts its receipt replaced and the numbers a
/// measure printed, and the check counts toward the saving; a broken or disputed one, or one with nothing to run,
/// does not count.
pub(crate) fn run_one(
    check: &Check,
    files: &[CheckFile],
    top: &Path,
    store: &mut Store,
    args: &RunArgs,
    local: bool,
) -> (CheckReport, Option<RunCount>) {
    let base = CheckReport { local, ..check_base(check) };
    let covered = match runners::cover::read_covered_code(check, top) {
        Ok(covered) => covered,
        Err(why) => return (broken(base, why), None),
    };
    let definition = check_definition_hash_with(check, files);
    let key = match make_key(&covered.hash, DefinitionHash::Hex(&definition)) {
        Ok(key) => key,
        Err(error) => return (broken(base, format!("tn cannot make this check's key: {error}")), None),
    };
    let stored = store.receipts(&check.id);
    // A `--failed` run's receipt stays in the store and replaces nothing in the directory, so it never settles.
    let settles = !args.failed && (args.fresh || check.fresh == Some(true));
    let rules = check_rules_of(check);
    let dispute = dispute_for_check(&stored, &key, &rules);
    if let (false, Some(dispute)) = (settles, &dispute) {
        return (disputed_report(base, dispute, disputed_names(top, store, dispute)), None);
    }
    let latest = latest_receipt(&stored, &definition).map(|stored| &stored.receipt);
    let names: Vec<String> = match (args.failed, latest) {
        (true, Some(latest)) => latest.tests.failures.iter().map(|failure| failure.name.clone()).collect(),
        _ => Vec::new(),
    };
    if args.failed && names.is_empty() {
        let reason = format!("no failing tests on record: tn run {}", check.id);
        return (CheckReport { verdict: Verdict::Unproven, reason: Some(reason), ..base }, None);
    }
    let may_answer = !(args.failed || args.fresh || check.fresh == Some(true) || store.unfinished(&check.id, &key));
    let answers = |sealed: bool, in_directory: bool| may_answer && (sealed || !args.sealed) && (in_directory || local);
    if let Some(answer) =
        answer_for_check(&stored, &key, &rules).filter(|a| answers(a.receipt.code.sealed, a.in_directory))
    {
        return answered(base, &answer.receipt, store, &check.id, &key);
    }
    let plan = RunPlan {
        check,
        files,
        top,
        covered,
        names,
        scope: match (args.failed, local) {
            (true, _) => RunScope::Failed,
            (false, true) => RunScope::NoCheckFile,
            (false, false) => RunScope::Whole,
        },
        sealed: args.sealed,
        last_list: latest.map(|latest| latest.tests.list.clone()),
        replaces: dispute.map_or_else(Vec::new, |dispute| dispute.receipts.into_iter().map(|r| r.id).collect()),
    };
    match run_locked(store, &key, plan) {
        (Ok(RunAnswer::Ran { receipt, published }), unrun) => {
            let file = published.shared.then(|| format!("validation/tensile/{}/{}.json", receipt.check.id, receipt.id));
            let report = not_run_by_name(report_from_run(base, &receipt, false, file), &unrun, &check.id);
            (with_receipt_parts(report, store), Some(run_count_of(&receipt, true)))
        }
        (Ok(RunAnswer::AnsweredByFirst(receipt)), _) => answered(base, &receipt, store, &check.id, &key),
        (Err(error), _) => (broken(base, error.to_string()), None),
    }
}

/// `receipt` answering the check, after any older agreeing receipts for `key` are removed under the folder's lock.
fn answered(
    base: CheckReport,
    receipt: &Receipt,
    store: &mut Store,
    check_id: &str,
    key: &ReceiptKey,
) -> (CheckReport, Option<RunCount>) {
    if let Err(error) = store.remove_agreeing_locked(check_id, key, WAIT_LINE_EVERY, &mut say_waiting) {
        // A line that cannot be written to stderr changes nothing about the answer.
        let _ = writeln!(std::io::stderr(), "tn: cannot remove the receipts the answer makes redundant: {error}");
    }
    (with_receipt_parts(report_from_run(base, receipt, true, None), store), Some(run_count_of(receipt, false)))
}

/// The check broken before anything ran, with why.
fn broken(base: CheckReport, reason: String) -> CheckReport {
    CheckReport { verdict: Verdict::Receipt(receipts::Verdict::Broken), reason: Some(reason), ..base }
}
