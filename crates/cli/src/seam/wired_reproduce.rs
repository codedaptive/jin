use super::open_store_at::open_store_at;
use std::path::Path;

use ccvcslib::{GitVcs, Vcs};
use checks::{Check, CheckIndex};
use receipts::{key_of, now_ms, Repeated, StagedRunOutput, DEFAULT_TOLERANCE};
use runners::reproduce::reproduce_measure_and_versions_in;
use runners::{CoveredCode, Watch};

use super::caller_env_of::caller_env_of;
use super::check_base::check_base;
use super::commit_checks::commit_checks;
use super::no_check_file_at_receipt::no_check_file_at_receipt;
use super::outside_entries::outside_entries;
use super::publish_locked::publish_locked;
use super::refusal::refusal;
use super::refuse_check_file_problems::refuse_check_file_problems;
use super::reproduce_receipt::reproduce_receipt;
use super::reproduce_scope::reproduce_scope;
use super::reproduce_target::reproduce_target;
use super::run_inputs_for::run_inputs_for;
use super::run_scratch::RunScratch;
use super::seam_error_from_git::seam_error_from_git;
use super::shared_folder::shared_folder;
use super::staged_log_of::staged_log_of;
use super::with_receipt_parts::with_receipt_parts;
use super::SeamError;
use crate::args::ReproduceArgs;
use crate::record::{claim_number, report_from_run, Against, RunInputs};
use crate::report::{CheckReport, ReproduceReport, Verdict};

pub(crate) fn wired_reproduce(folder: &Path, args: &ReproduceArgs) -> Result<ReproduceReport, SeamError> {
    refuse_check_file_problems(folder)?;
    let top = GitVcs::default().working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?;
    let mut store = open_store_at(&top)?;
    let (check_id, commit, first, claim) = reproduce_target(args, &store)?;
    let (oid, entries, files, checks) =
        commit_checks(&top, &commit).map_err(|e| no_check_file_at_receipt(e, args, &top))?;
    let manifests = receipts::CommitReader::new(&top, &oid)
        .map_err(|e| SeamError::Broke(format!("the code at {oid} cannot be read: {e}")))?;
    let check = checks.iter().find(|check| check.id == check_id).ok_or_else(|| SeamError::CannotReproduce {
        what: format!("no check {check_id} at {commit}"),
        fix: "ccjin checks".to_string(),
    })?;
    let scratch =
        RunScratch::new().map_err(|e| SeamError::Broke(format!("ccjin cannot make the run's scratch folder: {e}")))?;
    let base = run_inputs_for(&top);
    let outside = outside_entries(runners::outside_state(check, &top).map_err(SeamError::Broke)?);
    let started_ms = now_ms();
    let index = CheckIndex::new(&files);
    let (measure, tools) = reproduce_measure_and_versions_in(
        check,
        &index.measure_numbers(check),
        &top,
        &oid,
        &scratch.log,
        &scratch.scratch,
        &Watch::default(),
        &args.cargo_home.clone().unwrap_or_else(|| scratch.scratch.join("cargo-home")),
    );
    let Some(code_before) = measure.run.code_before.clone() else {
        return Err(SeamError::Broke(measure.run.outcome.reason));
    };
    let tolerance = args.tolerance.unwrap_or(DEFAULT_TOLERANCE);
    let first_verdict = first.as_ref().map(|first| first.receipt.outcome.verdict);
    let against = match (first, claim) {
        (Some(first), _) => match refusal(&first.receipt.code, args.at.is_some(), &code_before) {
            Some(reason) => {
                let verdict = Verdict::Receipt(measure.run.outcome.verdict);
                return Ok(cannot(check, verdict, &first.receipt, tolerance, reason));
            }
            None => Against::Receipt(Box::new(first)),
        },
        (None, Some(c)) => Against::Claim(claim_number(&c.name, c.value, c.unit.as_deref(), &measure.numbers)),
        (None, None) => return Err(SeamError::Broke("ccjin reproduce has neither a receipt nor a claim".to_string())),
    };
    let (staged, build) = staged_log_of(&store, check, &scratch.log).map_err(SeamError::Broke)?;
    let inputs = RunInputs {
        started_ms,
        log: staged.log.clone(),
        build,
        commit: Some(oid),
        clean: Some(true),
        tools,
        outside,
        caller_env: caller_env_of(check),
        ..base
    };
    let covered = CoveredCode { entries, hash: code_before };
    let (sealed, repeats, agreed, past) =
        reproduce_receipt(check, &index, &covered, &manifests, &measure, inputs, against, tolerance)?;
    let receipt = sealed.sealed.receipt.clone();
    let (scope, note) = reproduce_scope(folder, &check.id, &key_of(&receipt))?;
    let output = StagedRunOutput {
        sealed: sealed.sealed,
        test_names: sealed.test_names,
        scope,
        staged,
        results: sealed.results,
    };
    let published = publish_locked(&mut store, output, check)?;
    let file = published.shared.then(|| shared_folder(&store, &top, &receipt.id)).flatten();
    let file = file.map(|folder| format!("{folder}/{}.json", receipt.id));
    let mut report =
        with_receipt_parts(report_from_run(check_base(check), &receipt, false, file), &|id| store.full_receipt(id));
    report.notes.extend(note);
    Ok(ReproduceReport { check: report, repeats, tolerance, agreed, past, cannot: None, first_verdict })
}

fn cannot(check: &Check, verdict: Verdict, first: &receipts::Receipt, tolerance: f64, reason: &str) -> ReproduceReport {
    ReproduceReport {
        check: CheckReport { verdict, ..check_base(check) },
        repeats: Repeated::Receipt(first.id.clone()),
        tolerance,
        agreed: false,
        past: Vec::new(),
        cannot: Some(reason.to_string()),
        first_verdict: Some(first.outcome.verdict),
    }
}
