use crate::outcome::Outcome;
use crate::stop_cause::StopCause;

pub(crate) fn exit_outcome(code: Option<i32>, signal: Option<i32>, stopped: Option<StopCause>) -> Outcome {
    match (stopped, code, signal) {
        (Some(StopCause::Told), _, _) => Outcome::Told,
        (Some(StopCause::Hung), _, _) => Outcome::Hung,
        (Some(StopCause::OverLimit), _, _) => Outcome::OverLimit,
        (None, Some(code), _) => Outcome::Exited { code },
        (None, None, Some(signal)) => Outcome::KilledByOther { signal },
        (None, None, None) => Outcome::CouldNotStart {
            reason: "the program ended with neither an exit code nor a signal".to_owned(),
        },
    }
}
