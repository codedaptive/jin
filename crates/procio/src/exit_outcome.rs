//! `exit_outcome`: the outcome of a run that started, from its exit status and whether Tensile stopped it.

use crate::outcome::Outcome;
use crate::stop_cause::StopCause;

/// When Tensile stopped the tree, its cause decides, whatever the status says (the status then only shows Tensile's
/// own signal). Otherwise an exit code is `Exited`, and a signal with no code is `KilledByOther`.
pub(crate) fn exit_outcome(code: Option<i32>, signal: Option<i32>, stopped: Option<StopCause>) -> Outcome {
    match (stopped, code, signal) {
        (Some(StopCause::Hung), _, _) => Outcome::Hung,
        (Some(StopCause::OverLimit), _, _) => Outcome::OverLimit,
        (None, Some(code), _) => Outcome::Exited { code },
        (None, None, Some(signal)) => Outcome::KilledByOther { signal },
        (None, None, None) => Outcome::CouldNotStart {
            reason: "the program ended with neither an exit code nor a signal".to_owned(),
        },
    }
}
