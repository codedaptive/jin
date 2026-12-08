//! receipt_from_run: one run of a check turned into its sealed, scrubbed receipt and the parts publishing takes.
use checks::{Check, CheckIndex};
use runners::{CheckRun, CoveredCode};

use super::{full_receipt_from_run, run_output_from, RunInputs, SealedRun};

/// The receipt of `run` (spec s7) as `full_receipt_from_run` makes it, its files taken over `package` (a package
/// cover's paths worked out before the run; None for any other cover), scrubbed and sealed by `run_output_from` into
/// a `SealedRun`. Its log part and build time come in `inputs`, from the staged copy of the log; nothing is read from
/// the disk here. An error from `run_output_from` is returned and no receipt is made.
pub fn receipt_from_run(
    check: &Check,
    index: &CheckIndex<'_>,
    covered: &CoveredCode,
    package: Option<&[String]>,
    run: &CheckRun,
    inputs: RunInputs,
) -> Result<SealedRun, String> {
    run_output_from(full_receipt_from_run(check, index, covered, package, run, &inputs), run, inputs)
}
