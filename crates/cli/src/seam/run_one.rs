//! run_one: one selected check of `tn run`, answered from a receipt or run under the folder's lock (spec s7, s8,
//! s11, s13 `--failed`).
use super::check_base::check_base;
use super::not_run_by_name::not_run_by_name;
use super::run_locked::run_locked;
use super::run_plan::RunPlan;
use crate::args::RunArgs;
use crate::proof::latest_receipt;
use crate::record::{report_from_run, run_count_of};
use crate::report::{CheckReport, Verdict};
use crate::savings::RunCount;
use checks::{Check, CheckFile};
use receipts::{answer_for_key, check_definition_hash_with, make_key, DefinitionHash, RunAnswer, RunScope, Store};
use std::path::Path;

/// `check`'s report and its share of the saving, for the repository whose top is `top` and its open `store`. Its
/// definition hash is made with `files`, the check files it was read from, so a measure's numbers are in its key.
/// `local` is a run with no check file (`tn run -- <command>`): its report is marked local and its scope is "no
/// check file".
///
/// The covered code is read first; when it cannot be, the check is broken and nothing starts. With `--failed`,
/// the failing tests of the check's latest whole-run receipt of this definition are run, never answered from a
/// receipt; with none on record the check is unproven and nothing runs. When a test asked for by name did not run
/// (a runner that cannot run tests by name, or a name the receipt hid), a proven run is unproven, naming them; any
/// other verdict keeps its own verdict and reason. Otherwise, unless `--fresh`, the check's `fresh` or a run of it on this key that never finished says to run, a receipt that answers the key answers the
/// check and nothing starts or is written: for a declared check only one in validation/tensile/ (spec s7: never an
/// answer from the store alone), for a local one one in the store, where its receipts are kept (spec s4); under
/// `--sealed` only a sealed run's receipt answers (spec s8). Any other
/// case runs under the folder's lock. A check that ran or was answered counts toward the saving; a broken one, or
/// one with nothing to run, does not.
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
    if let Some(answer) = answer_for_key(&stored, &key).filter(|a| answers(a.receipt.code.sealed, a.in_directory)) {
        return (report_from_run(base, &answer.receipt, true, None), Some(run_count_of(&answer.receipt, false)));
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
    };
    match run_locked(store, &key, plan) {
        (Ok(RunAnswer::Ran { receipt, published }), unrun) => {
            let file = published.shared.then(|| format!("validation/tensile/{}/{}.json", receipt.check.id, receipt.id));
            let report = report_from_run(base, &receipt, false, file);
            (not_run_by_name(report, &unrun, &check.id), Some(run_count_of(&receipt, true)))
        }
        (Ok(RunAnswer::AnsweredByFirst(receipt)), _) => {
            (report_from_run(base, &receipt, true, None), Some(run_count_of(&receipt, false)))
        }
        (Err(error), _) => (broken(base, error.to_string()), None),
    }
}

/// The check broken before anything ran, with why.
fn broken(base: CheckReport, reason: String) -> CheckReport {
    CheckReport { verdict: Verdict::Receipt(receipts::Verdict::Broken), reason: Some(reason), ..base }
}
