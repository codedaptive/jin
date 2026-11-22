//! run_locked: one run of a check under the folder's run lock, and the receipt it keeps (spec s7, s11).
use super::run_inputs_for::run_inputs_for;
use super::run_plan::RunPlan;
use super::run_scratch::RunScratch;
use super::unrun_names::unrun_names;
use crate::record::{receipt_from_run, RunInputs};
use receipts::{now_ms, read_test_list, run_exclusive, ReceiptKey, RunAnswer, RunError, Store};
use runners::{RunOptions, Watch};
use std::io::{ErrorKind, Write};
use std::time::Duration;

/// How often a caller waiting on the run already going in the folder says so on stderr (spec s11).
const WAIT_LINE_EVERY: Duration = Duration::from_secs(10);

/// Runs the plan's check through `receipts::run_exclusive`: one run at a time in the folder, a waiting caller
/// answered by the first run's receipt for the same key and told on stderr at each interval that it waits. The run
/// is keyed on the covered code already read, and compared with the test list of the latest receipt where
/// validation/tensile/ still holds it; its log and scratch are in a `RunScratch`. With the answer come the names of
/// the plan that did not run (`unrun_names`), empty when this call did not run the check.
pub(super) fn run_locked(store: &mut Store, key: &ReceiptKey, plan: RunPlan<'_>) -> (Result<RunAnswer, RunError>, Vec<String>) {
    let mut on_wait = |_: Duration| {
        // A line that cannot be written to stderr changes nothing about the run.
        let _ = writeln!(std::io::stderr(), "tn: waiting for the run already going in this folder");
    };
    let mut unrun = Vec::new();
    let check = plan.check;
    let answer = run_exclusive(store, &check.id, key, WAIT_LINE_EVERY, &mut on_wait, || {
        let RunPlan { check, files, top, covered, names, scope, sealed, last_list } = plan;
        let scratch = RunScratch::new().map_err(|error| format!("tn cannot make the run's scratch folder: {error}"))?;
        let last_tests = last_list.as_deref().and_then(|list| read_test_list(top, &check.id, list));
        let earlier_list = last_list.filter(|_| last_tests.is_some());
        let options = RunOptions { names, sealed, last_tests, before: Some(covered.clone()) };
        let started_ms = now_ms();
        let run = runners::run_check(check, top, &scratch.log, &scratch.scratch, &Watch::default(), &options);
        unrun = unrun_names(&options.names, &run.entries);
        let log = match std::fs::read(&scratch.log) {
            Ok(log) => log,
            // A run that never started wrote no log.
            Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(format!("the run's log cannot be read: {error}")),
        };
        let inputs = RunInputs { scope, started_ms, sealed, earlier_list, log, ..run_inputs_for(top, check) };
        receipt_from_run(check, files, &covered, &run, inputs)
    });
    (answer, unrun)
}
