use std::time::Instant;

use crate::failed_wait::failed_wait;
use crate::outcome::Outcome;
use crate::stop_cause::StopCause;

pub(crate) fn exit_outcome(
    code: Option<i32>,
    signal: Option<i32>,
    stopped: Option<StopCause>,
    requested: bool,
    met: Instant,
) -> Outcome {
    match (stopped, code, signal) {
        (None, Some(code), _) => Outcome::Exited { code },
        (None, None, Some(signal)) => Outcome::KilledByOther { signal },
        _ => failed_wait(
            stopped,
            requested,
            "the program ended with neither an exit code nor a signal".to_owned(),
            met,
        ),
    }
}
