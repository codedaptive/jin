use super::store_mode::store_mode;
use super::outside_reads::OutsideReads;
use super::replaces_and_settles::replaces_and_settles;
use super::run_inputs_for::run_inputs_for;
use super::run_plan::RunPlan;
use super::run_scratch::RunScratch;
use super::say_waiting::say_waiting;
use super::staged_log_of::staged_log_of;
use super::unrun_names::unrun_names;
use crate::proof::cover_refs_with;
use crate::record::{receipt_from_run, RunInputs};
use receipts::{
    now_ms, open_store_mode, read_test_list, run_locked_staged, ReceiptKey, RunAnswer, RunError, RunScope, StagedRunOutput,
    Store, Verdict,
};
use runners::measure::{run_measure_and_versions_from, MeasureRun};
use runners::{CoveredCode, RunOptions, Watch};
use std::path::PathBuf;
use std::time::Duration;

pub(super) const WAIT_LINE_EVERY: Duration = Duration::from_secs(10);

pub(super) fn run_locked(
    store: &mut Store,
    key: &ReceiptKey,
    plan: RunPlan<'_, '_>,
    reads: &mut OutsideReads,
) -> (Result<RunAnswer, RunError>, Vec<String>, Option<PathBuf>) {
    let mut unrun = Vec::new();
    let mut moved = None;
    let check = plan.check;
    let narrowing = plan.narrowing;
    let run = |store: &Store| -> Result<StagedRunOutput, String> {
        let RunPlan {
            check, index, top, covered, package, names, scope, sealed, last_receipt, last_list, settles, live,
            caller_env, ..
        } = plan;
        let scratch =
            RunScratch::new().map_err(|error| format!("ccjin cannot make the run's scratch folder: {error}"))?;
        let last_tests = last_receipt
            .and_then(|id| store.listed_test_names(&id))
            .or_else(|| last_list.as_deref().and_then(|list| read_test_list(top, &check.id, list)));
        let earlier_list = last_list.filter(|_| last_tests.is_some());
        let options = RunOptions { names, sealed, last_tests, before: None };
        let receipt_covered = CoveredCode {
            entries: cover_refs_with(check, package.as_deref(), &covered.entries).into_iter().cloned().collect(),
            hash: covered.hash.clone(),
        };
        let outside = reads.fresh(check, top)?;
        let started_ms = now_ms();
        let (MeasureRun { run, numbers }, tools) = run_measure_and_versions_from(
            check,
            &index.measure_numbers(check),
            top,
            &scratch.log,
            &scratch.scratch,
            &Watch { pass_through: live, ..Watch::default() },
            &options,
            (covered, package.clone().unwrap_or_default()),
        );
        unrun = unrun_names(&options.names, &run.entries);
        moved = run.moved_results.clone();
        let base = run_inputs_for(top);
        let found = if scope == RunScope::Whole && run.outcome.verdict != Verdict::NotAvailable {
            open_store_mode(top, store_mode(index, &[]))
                .map_err(|error| {
                    format!("ccjin cannot open the store to read the receipts this run replaces: {error}")
                })?
                .replaced_on_platform(&check.id, key, &base.platform)
        } else {
            Vec::new()
        };
        let (replaces, settles) = replaces_and_settles(found, settles, &run.outcome.verdict);
        let (staged, build) = staged_log_of(store, check, &scratch.log)?;
        let inputs = RunInputs {
            scope,
            started_ms,
            sealed,
            earlier_list,
            replaces,
            settles,
            numbers,
            log: staged.log.clone(),
            build,
            tools,
            outside,
            caller_env,
            ..base
        };
        let sealed = receipt_from_run(check, index, &receipt_covered, package.as_deref(), &run, inputs)?;
        Ok(StagedRunOutput {
            sealed: sealed.sealed,
            test_names: sealed.test_names,
            scope: sealed.scope,
            staged,
            results: sealed.results,
        })
    };
    let parallel = check.parallel;
    let answer = run_locked_staged(store, &check.id, key, narrowing, parallel, WAIT_LINE_EVERY, &mut say_waiting, run);
    (answer, unrun, moved)
}
