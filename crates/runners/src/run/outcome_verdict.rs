//! `outcome_verdict`: the outcome procio's report gives on its own, without a reader.

use procio::Outcome as ProcOutcome;
use receipts::{Outcome, Verdict};

/// The outcome procio's `outcome` gives on its own. Stopped for a hang or for reaching the limit is `hung`; a
/// signal Tensile did not send and a program that could not start are `broken`; a program not installed is
/// `not available`, naming `program`. A run that exited is the reader's to decide, so `run_check` never brings
/// one here; given one, it is `broken`, since nothing read it. The exit code is set only for that exited run.
pub(crate) fn outcome_verdict(outcome: &ProcOutcome, program: &str) -> Outcome {
    let (verdict, reason) = match outcome {
        ProcOutcome::Exited { code } => {
            let reason = format!("the run exited with code {code} but no reader read it");
            return Outcome { verdict: Verdict::Broken, reason, exit_code: Some(*code) };
        }
        ProcOutcome::Hung => (Verdict::Hung, "no output and almost no CPU for a whole hang window".to_string()),
        ProcOutcome::OverLimit => (Verdict::Hung, "the run passed the check's limit".to_string()),
        ProcOutcome::KilledByOther { signal } => {
            (Verdict::Broken, format!("the run was killed by signal {signal}, which Tensile did not send"))
        }
        ProcOutcome::NotInstalled => (Verdict::NotAvailable, program.to_string()),
        ProcOutcome::CouldNotStart { reason } => (Verdict::Broken, format!("the run could not start: {reason}")),
    };
    Outcome { verdict, reason, exit_code: None }
}
