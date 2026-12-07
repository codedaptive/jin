//! receipt_from_run: one run of a check turned into its sealed, scrubbed receipt and the output publishing takes.
use checks::{Check, CheckFile};
use receipts::RunOutput;
use runners::{CheckRun, CoveredCode};

use super::{full_receipt_from_run, run_output_from, RunInputs};

/// The receipt of `run` (spec s7) as `full_receipt_from_run` makes it, its files taken over `package` (a package
/// cover's paths worked out before the run; None for any other cover), scrubbed and sealed by `run_output_from` into
/// the `RunOutput` the store publishes. An error from `run_output_from` is returned and no receipt is made.
pub fn receipt_from_run(
    check: &Check,
    files: &[CheckFile],
    covered: &CoveredCode,
    package: Option<&[String]>,
    run: &CheckRun,
    inputs: RunInputs,
) -> Result<RunOutput, String> {
    run_output_from(full_receipt_from_run(check, files, covered, package, run, &inputs), run, inputs)
}
