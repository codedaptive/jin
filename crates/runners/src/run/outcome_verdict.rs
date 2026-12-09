//! `outcome_verdict`: the outcome procio's report gives on its own, without a reader.

use procio::Outcome as ProcOutcome;
use receipts::{Outcome, Verdict};

/// The outcome procio's `outcome` gives on its own. Stopped for a hang or for reaching the limit is `hung`; a
/// signal Jin did not send and a program that could not start are `broken`. A program procio reports not installed
/// (no such file at its spawn) is `not available`, naming `program`, unless `inside` says `program` is the
/// repository's: then the repository is at fault, not the machine (spec s9), and it is `broken`, `<program> is in the
/// repository but could not be started: no such file, or its interpreter is missing`, since a script whose `#!`
/// interpreter is not there fails its spawn the same way. A run that exited is the reader's to decide, so `run_check`
/// never brings one here; given one, it is `broken`, since nothing read it. The exit code is set only for that
/// exited run.
pub(crate) fn outcome_verdict(outcome: &ProcOutcome, program: &str, inside: bool) -> Outcome {
    let (verdict, reason) = match outcome {
        ProcOutcome::Exited { code } => {
            let reason = format!("the run exited with code {code} but no reader read it");
            return Outcome { verdict: Verdict::Broken, reason, exit_code: Some(*code) };
        }
        ProcOutcome::Hung => (Verdict::Hung, "no output and almost no CPU for a whole hang window".to_string()),
        ProcOutcome::OverLimit => (Verdict::Hung, "the run passed the check's limit".to_string()),
        ProcOutcome::KilledByOther { signal } => {
            (Verdict::Broken, format!("the run was killed by signal {signal}, which ccjin did not send"))
        }
        ProcOutcome::NotInstalled if inside => (
            Verdict::Broken,
            format!(
                "{program} is in the repository but could not be started: no such file, or its interpreter is missing"
            ),
        ),
        ProcOutcome::NotInstalled => (Verdict::NotAvailable, program.to_string()),
        ProcOutcome::CouldNotStart { reason } => (Verdict::Broken, format!("the run could not start: {reason}")),
    };
    Outcome { verdict, reason, exit_code: None }
}
