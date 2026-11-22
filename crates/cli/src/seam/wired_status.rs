//! wired_status: what `tn status` answers through the checks, receipts and runners crates (spec s8).
use super::check_base::check_base;
use super::declared_checks::declared_checks;
use super::disputed_names::disputed_names;
use super::narrowing_for::narrowing_for;
use super::problem_from_checks::problem_from_checks;
use super::problem_from_signature::problem_from_signature;
use super::with_receipt_parts::with_receipt_parts;
use super::SeamError;
use crate::args::StatusArgs;
use crate::proof::{check_status, select_checks, StatusReads};
use crate::report::CheckReport;
use std::path::Path;

/// The checks `args` selects in the repository holding `folder`, each answered from the receipts the store
/// `.tensile/` knows of on the code it covers as it stands now; a check whose code cannot be read is unproven,
/// with why, all under `args`' `--here` and `--max-age`, with one time asked for every check. It starts no check;
/// under `--here` it asks each selected check's tools their versions, as that check's run would. Opening the store
/// rebuilds a missing or stale index from validation/tensile/ (item 5); a receipt in the store alone never proves
/// (spec s7). When a selected check is marked `signed`, the keys in validation/tensile.pub at the trusted ref
/// (`--trust`, else main) are read once, and each answer naming a signed check's standing receipt says whether it is
/// signed by one; keys that cannot be read are a problem in that file naming its fix. A check whose receipts in the
/// directory disagree on its code is disputed, naming the tests that both passed and failed as their lists and
/// skipped names in validation/tensile/ and the store give them; an answer whose receipt settled a dispute names the
/// receipts it replaced (once disputed), and one of a measure shows the numbers its receipt holds. Any problem in
/// the check files is the answer; no check selected is an empty answer.
pub(crate) fn wired_status(folder: &Path, args: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
    let d = declared_checks(folder)?;
    if !d.checked.problems.is_empty() {
        return Err(SeamError::Problems(d.checked.problems.iter().map(problem_from_checks).collect()));
    }
    let selected = select_checks(&d.checked.checks, &args.selectors, args.level.as_deref());
    if selected.is_empty() {
        return Ok(Vec::new());
    }
    let trust = args.trust.as_deref();
    let keys = selected
        .iter()
        .any(|c| c.signed)
        .then(|| receipts::read_trusted_keys(&d.top, trust))
        .transpose()
        .map_err(|e| SeamError::Problems(vec![problem_from_checks(&problem_from_signature(&e, trust))]))?;
    let store = receipts::open_store(&d.top)
        .map_err(|e| SeamError::Broke(format!("the store .tensile/ cannot be opened: {e}")))?;
    let signature = |s: &receipts::StoredReceipt| {
        keys.as_ref()
            .and_then(|k| store.signature_status(&s.receipt.id, k))
            .unwrap_or(receipts::SignatureStatus::Unsigned)
    };
    let disputed_tests = |dispute: &receipts::Dispute| disputed_names(&d.top, &store, dispute);
    let reads = StatusReads { signature: &signature, disputed_tests: &disputed_tests };
    let now = receipts::now_ms();
    let versions = |c: &checks::Check| runners::tool_versions(c, &d.top);
    Ok(selected
        .into_iter()
        .map(|c| {
            let covered = runners::cover::read_covered_code(c, &d.top);
            let narrowing = narrowing_for(c, &versions, args.here, args.max_age_ms, now);
            let covered = covered.as_ref().map_err(String::as_str);
            let report = check_status(c, &d.files, check_base(c), covered, &store.receipts(&c.id), &narrowing, &reads);
            with_receipt_parts(report, &store)
        })
        .collect())
}
