//! wired_reproduce: what `tn reproduce` does through the checks, runners and receipts crates (spec s7, s11, s14).
//! No sibling unit test: it runs git and the check and writes a real store. The ZIT
//! integration::reproduce_verb_tests::reproduce_verb_repeats_receipts_and_claims covers it.
use std::io::ErrorKind;
use std::path::Path;

use checks::Check;
use receipts::{key_of, now_ms, reproducible_at_commit, Repeated, DEFAULT_TOLERANCE};
use runners::reproduce::reproduce_measure;
use runners::{CoveredCode, Watch};

use super::check_base::check_base;
use super::commit_checks::commit_checks;
use super::folder_key::folder_key;
use super::publish_locked::publish_locked;
use super::reproduce_receipt::reproduce_receipt;
use super::reproduce_target::reproduce_target;
use super::run_inputs_for::run_inputs_for;
use super::run_scratch::RunScratch;
use super::seam_error_from_git::seam_error_from_git;
use super::with_receipt_parts::with_receipt_parts;
use super::SeamError;
use crate::args::ReproduceArgs;
use crate::record::{claim_number, report_from_run, Against, RunInputs};
use crate::report::{CheckReport, ReproduceReport, Verdict};

/// What the reason of a receipt that cannot be reproduced from its commit says (spec s14).
const NOT_CLEAN: &str = "the receipt's folder was not clean and its commit's covered code is not what ran";

/// Why a reproduce's receipt was not written. The receipts crate has no scope for a receipt kept in the store
/// alone, and a whole run's receipt goes into validation/tensile/ too, replacing the check's receipt there; so this
/// build keeps a reproduce receipt only when it answers for the folder's own code now (spec s14).
const NOT_KEPT: &str = concat!(
    "the code it ran is not this folder's code now, ",
    "and this build keeps a reproduce receipt only for the folder's own code"
);

/// Runs the check `args` names again at its commit and compares it with the receipt it repeats or the claim, in the
/// repository holding `folder`, opening the store `.tensile/` (made when missing). The check is read from the
/// commit's own check files (`commit_checks`); one of that id missing there is `CannotReproduce`. It runs through
/// `runners::reproduce::reproduce_measure` in a clean checkout of the commit, its log and scratch in a `RunScratch`.
/// A run whose covered code was never read wrote nothing and broke, with the run's reason. A repeated receipt
/// `receipts::reproducible_at_commit` refuses for the code that ran writes no receipt: the answer carries the run's
/// verdict and why it cannot be reproduced. Otherwise the run's receipt names the commit, a clean folder, the
/// numbers it printed and what it repeated (`reproduce_receipt`). When its key is the key of the folder's declared
/// check of that id over the folder's code now (`folder_key`), it is published as a whole run under the folder's
/// lock (`publish_locked`) into validation/tensile/ and the store, and the answer is its report, with the agreement.
/// Otherwise nothing is written: the answer carries the run's report with no receipt, the agreement and why it was
/// not kept. The tolerance is `args.tolerance`, else `receipts::DEFAULT_TOLERANCE`.
pub(crate) fn wired_reproduce(folder: &Path, args: &ReproduceArgs) -> Result<ReproduceReport, SeamError> {
    let top = procio::toplevel(folder).map_err(|e| seam_error_from_git(&e))?;
    let mut store = receipts::open_store(&top)
        .map_err(|e| SeamError::Broke(format!("the store .tensile/ cannot be opened: {e}")))?;
    let (check_id, commit, first, claim) = reproduce_target(args, &store)?;
    let (oid, entries, files, checks) = commit_checks(&top, &commit)?;
    let check = checks.iter().find(|check| check.id == check_id).ok_or_else(|| SeamError::CannotReproduce {
        what: format!("no check {check_id} at {commit}"),
        fix: "tn checks".to_string(),
    })?;
    let scratch =
        RunScratch::new().map_err(|e| SeamError::Broke(format!("tn cannot make the run's scratch folder: {e}")))?;
    let base = run_inputs_for(&top, check);
    let started_ms = now_ms();
    let measure = reproduce_measure(
        check,
        &checks::measure_numbers(&files, check),
        &top,
        &oid,
        &scratch.log,
        &scratch.scratch,
        &Watch::default(),
    );
    let Some(code_before) = measure.run.code_before.clone() else {
        return Err(SeamError::Broke(measure.run.outcome.reason));
    };
    let tolerance = args.tolerance.unwrap_or(DEFAULT_TOLERANCE);
    let against = match (first, claim) {
        (Some(first), _) if !reproducible_at_commit(&first.receipt.code, &code_before) => {
            let verdict = Verdict::Receipt(measure.run.outcome.verdict);
            return Ok(cannot(check, verdict, Repeated::Receipt(first.receipt.id), tolerance));
        }
        (Some(first), _) => Against::Receipt(Box::new(first)),
        (None, Some(c)) => Against::Claim(claim_number(&c.name, c.value, c.unit.as_deref(), &measure.numbers)),
        (None, None) => return Err(SeamError::Broke("tn reproduce has neither a receipt nor a claim".to_string())),
    };
    let inputs = RunInputs { started_ms, log: run_log(&scratch.log)?, commit: Some(oid), clean: Some(true), ..base };
    let covered = CoveredCode { entries, hash: code_before };
    let (output, repeats, agreed, past) =
        reproduce_receipt(check, &files, &covered, &measure, inputs, against, tolerance)?;
    let receipt = &output.sealed.receipt;
    if folder_key(folder, &check.id) != Some(key_of(receipt)) {
        let ran = report_from_run(check_base(check), receipt, false, None);
        let report = CheckReport { receipt: None, numbers: measure.numbers, ..ran };
        let unkept = Some(NOT_KEPT.to_string());
        return Ok(ReproduceReport { check: report, repeats, tolerance, agreed, past, cannot: None, unkept });
    }
    let published = publish_locked(&mut store, &output)?;
    let file = published.shared.then(|| format!("validation/tensile/{}/{}.json", receipt.check.id, receipt.id));
    let report = with_receipt_parts(report_from_run(check_base(check), receipt, false, file), &store);
    Ok(ReproduceReport { check: report, repeats, tolerance, agreed, past, cannot: None, unkept: None })
}

/// The answer for a receipt that cannot be reproduced from its commit: the run's verdict, no receipt, not agreed.
fn cannot(check: &Check, verdict: Verdict, repeats: Repeated, tolerance: f64) -> ReproduceReport {
    ReproduceReport {
        check: CheckReport { verdict, ..check_base(check) },
        repeats,
        tolerance,
        agreed: false,
        past: Vec::new(),
        cannot: Some(NOT_CLEAN.to_string()),
        unkept: None,
    }
}

/// The run's log; a run that never started wrote none, which is an empty log.
fn run_log(path: &Path) -> Result<Vec<u8>, SeamError> {
    match std::fs::read(path) {
        Ok(log) => Ok(log),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(SeamError::Broke(format!("the run's log cannot be read: {error}"))),
    }
}
