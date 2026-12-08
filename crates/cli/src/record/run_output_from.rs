//! run_output_from: a full receipt scrubbed and sealed, in the output publishing takes.
use receipts::{
    scrub_full_receipt, scrub_test_name, seal_full_receipt_built, sha256_hex, FullReceipt, LogPart, RunOutput,
};
use runners::{CheckRun, TestEntry, TestOutcome};
use serde_json::{json, Value};

use super::RunInputs;
use crate::build_id::this_build;

/// `full` with its log part set from `log` (its length in characters, of its bytes read as UTF-8 with a bad sequence
/// counting as one, and its SHA-256), scrubbed with `inputs.scrub` and then sealed as made by this build
/// (`this_build`) and signed by it, in the `RunOutput` the store publishes, beside the run's scrubbed test names,
/// `inputs.scope` and `log`. The output's results are one object per entry of `run`: `name`, `outcome` (`passed`,
/// `failed` or `skipped`), `place` and `message` (`null` where absent).
/// When the seal refuses the receipt, its error is returned and nothing is made.
pub fn run_output_from(mut full: FullReceipt, run: &CheckRun, inputs: RunInputs, log: Vec<u8>) -> Result<RunOutput, String> {
    full.receipt.log = LogPart {
        chars: u64::try_from(String::from_utf8_lossy(&log).chars().count()).unwrap_or(u64::MAX),
        hash: sha256_hex(&log),
    };
    Ok(RunOutput {
        // The seal refuses a number, a claim's value or a tolerance that is not finite; runners gives a measure's
        // numbers finite only, and the arguments of `ccjin reproduce` refuse a claim or a tolerance that is not.
        sealed: seal_full_receipt_built(scrub_full_receipt(full, &inputs.scrub), this_build()).map_err(|error| error.to_string())?,
        test_names: run.entries.iter().map(|entry| scrub_test_name(&entry.name)).collect(),
        scope: inputs.scope,
        results: Value::Array(run.entries.iter().map(result_json).collect()),
        log,
    })
}

fn result_json(entry: &TestEntry) -> Value {
    let outcome = match entry.outcome {
        TestOutcome::Passed => "passed",
        TestOutcome::Failed => "failed",
        TestOutcome::Skipped => "skipped",
    };
    json!({ "name": entry.name, "outcome": outcome, "place": entry.place, "message": entry.message })
}
