//! reproduce_receipt: a reproduce's run turned into its receipt, compared with what it repeats (spec s7, s14).
//! No sibling unit test: its run comes from a real reproduce. The ZIT
//! integration::reproduce_verb_tests::reproduce_verb_repeats_receipts_and_claims covers it.
use checks::{Check, CheckFile};
use receipts::{Repeated, ReproducesPart, RunOutput};
use runners::measure::MeasureRun;
use runners::CoveredCode;

use super::SeamError;
use crate::record::{agreement, full_receipt_from_run, run_output_from, Against, RunInputs};
use crate::report::PastNumber;

/// The output publishing takes for `measure`'s run of `check` (read from `files`) over `covered`, with `inputs`
/// and the numbers the run printed, beside what it repeated, whether it agreed with `against` within `tolerance`
/// (`record::agreement`) and the first numbers past it. Its receipt's `reproduces` part names the repeated receipt
/// by its id, or the claim, with the tolerance and the agreement. A receipt that cannot be made or sealed broke the
/// run.
pub(super) fn reproduce_receipt(
    check: &Check,
    files: &[CheckFile],
    covered: &CoveredCode,
    measure: &MeasureRun,
    inputs: RunInputs,
    against: Against,
    tolerance: f64,
) -> Result<(RunOutput, Repeated, bool, Vec<PastNumber>), SeamError> {
    let inputs = RunInputs { numbers: measure.numbers.clone(), ..inputs };
    let mut full = full_receipt_from_run(check, files, covered, &measure.run, &inputs)
        .map_err(|error| SeamError::Broke(format!("ccjin cannot make the receipt: {error}")))?;
    let (agreed, past) = agreement(&full, &against, tolerance);
    let repeats = match against {
        Against::Receipt(first) => Repeated::Receipt(first.receipt.id),
        Against::Claim(claim) => Repeated::Claim(claim),
    };
    full.reproduces = Some(ReproducesPart { repeats: repeats.clone(), tolerance, agreed });
    let output = run_output_from(full, &measure.run, inputs)
        .map_err(|error| SeamError::Broke(format!("ccjin cannot seal the receipt: {error}")))?;
    Ok((output, repeats, agreed, past))
}
