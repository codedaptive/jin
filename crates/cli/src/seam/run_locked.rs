//! run_locked: one run of a check under the run locks its `parallel` flag asks for, and the receipt it keeps
//! (spec s7, s8, s11).
use super::caller_env_of::caller_env_of;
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
    now_ms, open_store, read_test_list, run_locked_staged, ReceiptKey, RunAnswer, RunError, RunScope, StagedRunOutput,
    Store, Verdict,
};
use runners::measure::{run_measure_and_versions_from, MeasureRun};
use runners::{CoveredCode, RunOptions, Watch};
use std::path::PathBuf;
use std::time::Duration;

/// How often a caller waiting on the run already going in the folder says so on stderr (spec s11).
pub(super) const WAIT_LINE_EVERY: Duration = Duration::from_secs(10);

/// Runs the plan's check through `receipts::run_locked_staged`: a parallel check takes only its own lock and never
/// waits for another check; a non-parallel one takes the folder's lock, then its own. A waiting caller is answered by
/// the first run's receipt for the same key when the plan's narrowing (`run_narrowing`) admits it
/// (another build's, an unsigned one, or under `here` one made with other tools, or under other outside state, leaves
/// the caller to run itself), and told on stderr at each interval that it waits. The run is keyed on the covered code
/// already read. It is compared with the test list of the latest whole-run receipt on its platform where
/// validation/jin/ still holds it; its log and scratch are in a `RunScratch`. Once the run has finished, its log is
/// staged into the store (`staged_log_of`): the receipt is sealed from the staged copy's log part, its build time is
/// read from that copy before it is published, and the copy itself is what the store keeps, so no log text is held. A
/// staged log that is not the receipt's log part is refused at publishing and comes back as `RunError::Publish`. The
/// check runs through `runners::measure::run_measure_and_versions_from` with the numbers the plan's index reads for it
/// (`CheckIndex::measure_numbers`), given the before read and its package paths as one pair: it resolves no package
/// of its own, and its after-run hash is taken over those paths. The receipt's files are
/// taken over the before code's covered entries and the plan's package paths, both read before the run, so nothing
/// the run changes on disk moves them. A check that is not a measure gets `run_check`'s run and no numbers; a measure
/// is run as a command and its verdict read from the numbers it printed (spec s15: proven, failed past a limit,
/// broken when one is missing). Its receipt names in `replaces` every same-key directory receipt of the check on this
/// platform, read under the lock from a store opened afresh there (a whole run's only), with the plan's `settles`,
/// the dispute it settles, named in both (`replaces_and_settles`; a not-available run names neither); the numbers a
/// measure printed; and, as its tools, the versions that run asked (inside the sealed copy for a sealed run; none for
/// a run that never started). Its `code.outside` is the outside inputs read under the locks, just before the run
/// (`OutsideReads::fresh` on `reads`); a read that fails breaks the check and nothing starts.
/// With the answer come the names of the plan that did not run (`unrun_names`), empty when this call did not run the
/// check, and where the run moved an earlier results file (`CheckRun::moved_results`), None when this call did not
/// run the check or nothing was moved. Under `--live` the run's output also passes through on stderr.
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
        let RunPlan { check, index, top, covered, package, names, scope, sealed, last_list, settles, live, .. } = plan;
        let scratch =
            RunScratch::new().map_err(|error| format!("ccjin cannot make the run's scratch folder: {error}"))?;
        let last_tests = last_list.as_deref().and_then(|list| read_test_list(top, &check.id, list));
        let earlier_list = last_list.filter(|_| last_tests.is_some());
        let options = RunOptions { names, sealed, last_tests, before: None };
        // The receipt's covered code: only the entries its files are taken from, so the run's full copy is the one
        // held while it runs; `full_receipt_from_run` filters them the same way and reads only the hash besides.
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
            // An empty package is exact for repository and paths covers: the runner reads it only for a package cover.
            (covered, package.clone().unwrap_or_default()),
        );
        unrun = unrun_names(&options.names, &run.entries);
        moved = run.moved_results.clone();
        let base = run_inputs_for(top);
        // A store opened here, under the lock: the one in hand is refreshed only when its caller waited, so a run
        // that landed between its open and an unwaited lock would go unnamed.
        let found = if scope == RunScope::Whole && run.outcome.verdict != Verdict::NotAvailable {
            open_store(top)
                .map_err(|error| {
                    format!("ccjin cannot open the store to read the receipts this run replaces: {error}")
                })?
                .replaced_on_platform(&check.id, key, &base.platform)
        } else {
            Vec::new()
        };
        let (replaces, settles) = replaces_and_settles(found, settles, &run.outcome.verdict);
        // Staged once the run has returned; a process it started can still write after a kill, so the staged copy,
        // not the file, is the log the receipt is sealed from and the store keeps.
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
            caller_env: caller_env_of(check),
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
