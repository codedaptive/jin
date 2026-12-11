//! run_one: one selected check of `ccjin run`, answered from a receipt or run under its run locks (spec s7, s8,
//! s11, s13 `--failed`).
use super::caller_env_of::caller_env_of;
use super::check_base::check_base;
use super::covered_and_key::covered_and_key;
use super::dispute_reply::dispute_reply;
use super::keyed_cover::KeyedCover;
use super::other_platform_verdict::other_platform_verdict;
use super::outside_reads::OutsideReads;
use super::ran_reply::ran_reply;
use super::rerun_mismatch::rerun_mismatch;
use super::reply_with_receipt::reply_with_receipt;
use super::run_narrowing::run_narrowing;
use super::run_plan_for::run_plan_for;
use super::standing_answer::standing_answer;
use crate::args::RunArgs;
use crate::proof::{caller_env_differs, latest_here};
use crate::report::{CheckReport, Verdict};
use crate::savings::RunCount;
use checks::{Check, CheckIndex};
use receipts::{
    answer_on_platform, check_rules_of, current_platform, dispute_for_check, flaky_counts, narrowed_for_platforms,
    standing_for_key, CheckAnswer, Narrowing, ReceiptKey, Store,
};
use runners::FolderRead;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn run_one(
    check: &Check,
    index: &CheckIndex<'_>,
    top: &Path,
    store: &mut Store,
    args: &RunArgs,
    local: bool,
    before: Option<FolderRead>,
    reads: &mut OutsideReads,
) -> (CheckReport, Option<RunCount>) {
    let rules = check_rules_of(check);
    let base = CheckReport { local, adhoc: if local { check.run.clone() } else { Vec::new() }, ..check_base(check) };
    let caller_env = caller_env_of(check);
    let ready = covered_and_key(check, index, top, before)
        .and_then(|cover| Ok((cover, run_narrowing(check, top, args, reads.kept(check, top)?, caller_env.clone()))));
    let (KeyedCover { covered, definition, key, package }, narrowing) = match ready {
        Ok(ready) => ready,
        Err(why) => return broken(base, why),
    };
    let base = CheckReport { flaky_counts: flaky_counts(&rules, &narrowing), ..base };
    let all = store.receipts(&check.id);
    let stored = narrowed_for_platforms(&all, &narrowing, &rules.platforms);
    let (settles, may_answer) = settles_and_may_answer(check, args, store, &key);
    let dispute = dispute_for_check(&stored, &key, &rules);
    let standing = standing_for_key(&stored, &key, &rules, &narrowing);
    let over = |own: Option<&receipts::Receipt>| other_platform_verdict(&standing, own, &rules, &narrowing);
    let CheckAnswer { answer, owed } = answer_on_platform(&stored, &key, &rules, &current_platform());
    let (answer, file) = answer
        .filter(|a| may_answer && (a.receipt.code.sealed || !args.sealed))
        .and_then(|a| standing_answer(store, top, a, local, &key, &rules, &narrowing, args.sealed, check.parallel))
        .unzip();
    let (report, count) = match (dispute.as_ref().filter(|_| !settles), answer) {
        (Some(unsettled), answer) => {
            let failed = answer.filter(|a| a.receipt.outcome.verdict == receipts::Verdict::Failed);
            let shown = failed.or_else(|| over(None));
            dispute_reply(base, unsettled, shown.as_ref(), &owed, store, &key, check.parallel)
        }
        (None, Some(answer)) => {
            let shown = over(Some(&answer.receipt)).map_or(answer.receipt, |other| other.receipt);
            reply_with_receipt(base, &shown, None, &owed, store, &key, check.parallel)
        }
        (None, None) => match reads.fresh(check, top).map(|now| Narrowing { outside: Some(now), ..narrowing.clone() }) {
            Err(why) => broken(base, why),
            Ok(fresh) => match run_plan_for(
                check, index, top, covered, package, latest_here(&all, &definition, &current_platform()).as_ref(),
                dispute, args, local, &fresh, caller_env) {
                Ok(plan) => {
                    let (report, count) = ran_reply(base, plan, &owed, store, &key, &|own| over(Some(own)), reads);
                    let rerun = may_answer.then(|| rerun_mismatch(&all, &key, &narrowing)).flatten();
                    let differing = if may_answer { run_caller_env(&all, &key, &narrowing) } else { Vec::new() };
                    (CheckReport { rerun, caller_env: differing, ..report }, count)
                }
                Err(reason) => (CheckReport { verdict: Verdict::Unproven, reason: Some(reason), ..base }, None),
            },
        },
    };
    (CheckReport { receipt_file: file.flatten().or(report.receipt_file), ..report }, count)
}

fn run_caller_env(all: &[receipts::StoredReceipt], key: &ReceiptKey, narrowing: &Narrowing) -> Vec<String> {
    caller_env_differs(&receipts::narrowed_candidates(all, &Narrowing::default()), key, &current_platform(), narrowing.caller_env.as_ref())
        .map(|(_, names)| names)
        .unwrap_or_default()
}

/// `base` broken for `why`, with no count.
fn broken(base: CheckReport, why: String) -> (CheckReport, Option<RunCount>) {
    (CheckReport { verdict: Verdict::Receipt(receipts::Verdict::Broken), reason: Some(why), ..base }, None)
}

/// Whether this run settles a dispute on `key`, and whether a receipt may answer the check in place of a run. A whole
/// run under `--fresh`, or of a check marked `fresh`, settles; a `--failed` run never does, since its receipt stays in
/// the store and replaces nothing in the directory. No receipt answers `--failed`, `--fresh`, a `fresh` check, or a
/// check with a run on `key` that never finished.
fn settles_and_may_answer(check: &Check, args: &RunArgs, store: &Store, key: &ReceiptKey) -> (bool, bool) {
    let fresh = args.fresh || check.fresh == Some(true);
    (!args.failed && fresh, !(args.failed || fresh || store.unfinished(&check.id, key)))
}
