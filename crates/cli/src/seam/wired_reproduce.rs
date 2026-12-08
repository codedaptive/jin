//! wired_reproduce: what `ccjin reproduce` does through the checks, runners and receipts crates (spec s7, s11, s14).
//! No sibling unit test: it runs git and the check and writes a real store. These ZITs cover it:
//! integration::reproduce_verb_tests (reproduce_verb_repeats_receipts_and_claims,
//! reproduce_verb_receipt_records_the_checkout_tool_versions) and
//! integration::reproduce_at_verb_tests::reproduce_verb_at_reproduces_where_the_commit_holds_the_receipts_code.
use std::path::Path;

use ccvcslib::{GitVcs, Vcs};
use checks::{Check, CheckIndex};
use receipts::{
    key_of, now_ms, ran_on_commit_code, reproducible_at_commit, CodePart, Repeated, StagedRunOutput, DEFAULT_TOLERANCE,
};
use runners::reproduce::reproduce_measure_and_versions_in;
use runners::{CoveredCode, Watch};

use super::check_base::check_base;
use super::commit_checks::commit_checks;
use super::publish_locked::publish_locked;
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

/// What the reason of a receipt that cannot be reproduced from its commit says (spec s14).
const NOT_CLEAN: &str = "the receipt's folder was not clean and its commit's covered code is not what ran";
/// What the reason of a receipt that cannot be reproduced at the `--at` commit says.
const NOT_AT: &str = "the covered code at the --at commit is not what the receipt ran";

/// Runs the check `args` names again at its commit and compares it with the receipt it repeats or the claim, in the
/// repository holding `folder`, opening the store `.jin/` (made when missing). The check is read from the commit's own
/// check files (`commit_checks`), one `CheckIndex` over which gives its numbers and its receipt's definition; one of
/// that id missing there is `CannotReproduce`. It runs through `runners::reproduce::reproduce_measure_and_versions_in`
/// in a clean checkout of the commit, its log and scratch in a `RunScratch`. Cargo's cache is the environment's
/// `CARGO_HOME` when set, else `args.cargo_home` (dispatch sets the state folder's `cargo-home`), else `cargo-home`
/// under the run's scratch. The receipt's tools are the versions that run asked in the checkout (none when it never
/// starts). A run that failed or broke while cargo was offline is broken, its reason (runners') naming `cargo fetch`.
/// A run whose covered code was never read wrote nothing and broke, with the run's reason. A repeated receipt
/// `receipts::reproducible_at_commit` refuses for the code that ran writes no receipt: the answer carries the run's
/// verdict and why it cannot be reproduced. With `--at`, `receipts::ran_on_commit_code` decides instead: only a
/// receipt whose covered code hashes to the commit's is reproduced, clean folder or not (`refusal`). Otherwise the
/// run's log is staged into the store (`staged_log_of`), and its receipt, sealed from the staged copy's log part with
/// the build time read from that copy, names the commit, a clean folder, the numbers it printed and what it repeated
/// (`reproduce_receipt`). It is published with the staged copy under its check's locks (`publish_locked`; a log
/// changed since staging is refused and broke the run) and always kept in the store, scoped by `reproduce_scope`
/// (spec s14): a whole run, so also in validation/jin/, when its key is the folder's declared check's key over the
/// folder's code now; else a `RunScope::Reproduce` run, in the store only, and when the folder's checks or code cannot
/// be read the report's notes say so and why. The answer is its report, with its receipt file only when it went into
/// validation/jin/, and the agreement. The tolerance is `args.tolerance`, else `receipts::DEFAULT_TOLERANCE`.
pub(crate) fn wired_reproduce(folder: &Path, args: &ReproduceArgs) -> Result<ReproduceReport, SeamError> {
    let top = GitVcs::default().working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?;
    let mut store = receipts::open_store(&top)
        .map_err(|e| SeamError::Broke(format!("the store .jin/ cannot be opened: {e}")))?;
    let (check_id, commit, first, claim) = reproduce_target(args, &store)?;
    let (oid, entries, files, checks) = commit_checks(&top, &commit)?;
    let manifests = receipts::CommitReader::new(&top, &oid)
        .map_err(|e| SeamError::Broke(format!("the code at {oid} cannot be read: {e}")))?;
    let check = checks.iter().find(|check| check.id == check_id).ok_or_else(|| SeamError::CannotReproduce {
        what: format!("no check {check_id} at {commit}"),
        fix: "ccjin checks".to_string(),
    })?;
    let scratch =
        RunScratch::new().map_err(|e| SeamError::Broke(format!("ccjin cannot make the run's scratch folder: {e}")))?;
    let base = run_inputs_for(&top);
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
    let against = match (first, claim) {
        (Some(first), _) => match refusal(&first.receipt.code, args.at.is_some(), &code_before) {
            Some(reason) => {
                let verdict = Verdict::Receipt(measure.run.outcome.verdict);
                return Ok(cannot(check, verdict, Repeated::Receipt(first.receipt.id), tolerance, reason));
            }
            None => Against::Receipt(Box::new(first)),
        },
        (None, Some(c)) => Against::Claim(claim_number(&c.name, c.value, c.unit.as_deref(), &measure.numbers)),
        (None, None) => return Err(SeamError::Broke("ccjin reproduce has neither a receipt nor a claim".to_string())),
    };
    // Staged only once the run is not refused, so a refused run stages nothing.
    let (staged, build) = staged_log_of(&store, check, &scratch.log).map_err(SeamError::Broke)?;
    let inputs = RunInputs {
        started_ms,
        log: staged.log.clone(),
        build,
        commit: Some(oid),
        clean: Some(true),
        tools,
        ..base
    };
    let covered = CoveredCode { entries, hash: code_before };
    let (sealed, repeats, agreed, past) =
        reproduce_receipt(check, &index, &covered, &manifests, &measure, inputs, against, tolerance)?;
    let receipt = sealed.sealed.receipt.clone();
    let (scope, note) = reproduce_scope(folder, &check.id, &key_of(&receipt));
    let output =
        StagedRunOutput { sealed: sealed.sealed, test_names: sealed.test_names, scope, staged, results: sealed.results };
    let published = publish_locked(&mut store, output, check)?;
    let file = published
        .shared
        .then(|| shared_folder(&store, &top, &receipt.id))
        .flatten()
        .map(|folder| format!("{folder}/{}.json", receipt.id));
    let mut report =
        with_receipt_parts(report_from_run(check_base(check), &receipt, false, file), &|id| store.full_receipt(id));
    report.notes.extend(note);
    Ok(ReproduceReport { check: report, repeats, tolerance, agreed, past, cannot: None })
}

/// The answer for a receipt that cannot be reproduced from its commit, or at the `--at` commit: the run's verdict, no
/// receipt, not agreed, and `reason`.
fn cannot(check: &Check, verdict: Verdict, repeats: Repeated, tolerance: f64, reason: &str) -> ReproduceReport {
    ReproduceReport {
        check: CheckReport { verdict, ..check_base(check) },
        repeats,
        tolerance,
        agreed: false,
        past: Vec::new(),
        cannot: Some(reason.to_string()),
    }
}

/// Why a receipt that ran `code` cannot be reproduced where the covered code hashes to `commit_code`, or `None` when
/// it can. At an `--at` commit (`at`) the hashes alone decide: a clean receipt's folder stood at its own commit.
fn refusal(code: &CodePart, at: bool, commit_code: &str) -> Option<&'static str> {
    if at {
        return (!ran_on_commit_code(code, commit_code)).then_some(NOT_AT);
    }
    (!reproducible_at_commit(code, commit_code)).then_some(NOT_CLEAN)
}
