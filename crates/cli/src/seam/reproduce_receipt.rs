//! reproduce_receipt: a reproduce's run turned into its receipt, compared with what it repeats (spec s7, s14).
//! No sibling unit test: its run comes from a real reproduce. The ZIT
//! integration::reproduce_verb_tests::reproduce_verb_repeats_receipts_and_claims covers it.
use checks::{Check, CheckIndex};
use receipts::{Repeated, ReproducesPart};
use runners::measure::MeasureRun;
use runners::CoveredCode;

use super::SeamError;
use crate::proof::package_paths_at;
use crate::record::{agreement, full_receipt_from_run, run_output_from, Against, RunInputs, SealedRun};
use crate::report::PastNumber;

/// The sealed receipt of `measure`'s run of `check` (`index` over the check files it was read from) over `covered`, a
/// package cover's paths worked out from the manifests `manifests` reads, with `inputs` (holding the staged log's part
/// and the build time read from it) and the numbers the run printed, beside what it repeated, whether it agreed with
/// `against` within `tolerance` (`record::agreement`) and the first numbers past it. Its receipt's `reproduces` part
/// names the repeated receipt by its id, or the claim, with the tolerance and the agreement. A receipt that cannot be
/// made (a package cover that cannot be resolved) or sealed broke the run.
// Each argument is a separate thing wired_reproduce already holds; a struct of them would only rename that call.
#[allow(clippy::too_many_arguments)]
pub(super) fn reproduce_receipt(
    check: &Check,
    index: &CheckIndex<'_>,
    covered: &CoveredCode,
    manifests: &dyn checks::RepoReader,
    measure: &MeasureRun,
    inputs: RunInputs,
    against: Against,
    tolerance: f64,
) -> Result<(SealedRun, Repeated, bool, Vec<PastNumber>), SeamError> {
    let inputs = RunInputs { numbers: measure.numbers.clone(), ..inputs };
    // The folder on disk is the working copy, not the commit that ran: a package cover's paths are worked out from
    // the commit's manifests through `manifests`, which the run cannot change, and nothing is read from the working
    // copy.
    let package = package_paths_at(manifests, check)
        .map_err(|error| SeamError::Broke(format!("ccjin cannot make the receipt: {error}")))?;
    let mut full = full_receipt_from_run(check, index, covered, package.as_deref(), &measure.run, &inputs);
    let (agreed, past) = agreement(&full, &against, tolerance);
    let repeats = match against {
        Against::Receipt(first) => Repeated::Receipt(first.receipt.id),
        Against::Claim(claim) => Repeated::Claim(claim),
    };
    full.reproduces = Some(ReproducesPart { repeats: repeats.clone(), tolerance, agreed });
    let sealed = run_output_from(full, &measure.run, inputs)
        .map_err(|error| SeamError::Broke(format!("ccjin cannot seal the receipt: {error}")))?;
    Ok((sealed, repeats, agreed, past))
}
