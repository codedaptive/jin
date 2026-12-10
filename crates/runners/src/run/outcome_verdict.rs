//! `outcome_verdict`: the outcome procio's report gives on its own, without a reader.

use procio::Outcome as ProcOutcome;
use receipts::{Outcome, Verdict};

use super::in_repository_but::in_repository_but;

/// The outcome procio's `outcome` gives on its own. Stopped for a hang or for reaching the limit is `hung`; a
/// signal Jin did not send and a program that could not start are `broken`. For a hang, the limit or such a signal
/// alone, `broken` is asked for a reason: the line the run printed that says it broke, or why its log could not be
/// read. Given one, the run is `broken` with that reason, since a line that says the run broke outranks how it ended
/// and a log that cannot be read is broken (spec s9, s11). A program procio reports not installed
/// (no such file at its spawn) is `not available`, naming `program`, unless `inside` says `program` is the
/// repository's: then the repository is at fault, not the machine, and the reason names the path and whether it is
/// missing or cannot be executed (spec s9). `present` says whether a file is at the program's path, looked for as
/// `unfound_tool` does, and only for that in-repository program: with none it is `broken`, `<program> is in the
/// repository but missing`; with one it is `broken`, `<program> is in the repository but cannot be executed: its
/// interpreter is missing`, since a file that is there fails its spawn with no such file when its interpreter (a `#!`
/// line's program, or a binary's dynamic loader) is not there. A run that exited is the reader's to decide, so
/// `run_check` never brings one here; given one, it is `broken`, since nothing read it. The exit code is set only for
/// that exited run.
pub(crate) fn outcome_verdict(
    outcome: &ProcOutcome,
    program: &str,
    inside: bool,
    present: &dyn Fn() -> bool,
    broken: &dyn Fn() -> Option<String>,
) -> Outcome {
    if matches!(outcome, ProcOutcome::Hung | ProcOutcome::OverLimit | ProcOutcome::KilledByOther { .. }) {
        if let Some(reason) = broken() {
            return Outcome { verdict: Verdict::Broken, reason, exit_code: None };
        }
    }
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
        ProcOutcome::NotInstalled if inside => {
            let lack = if present() { "cannot be executed: its interpreter is missing" } else { "missing" };
            (Verdict::Broken, in_repository_but(program, lack))
        }
        ProcOutcome::NotInstalled => (Verdict::NotAvailable, program.to_string()),
        ProcOutcome::CouldNotStart { reason } => (Verdict::Broken, format!("the run could not start: {reason}")),
    };
    Outcome { verdict, reason, exit_code: None }
}
