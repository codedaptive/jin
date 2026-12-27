use super::{start_fault, stop_flags, unfinished};
use cjin_tracer::Traced;
use procio::Outcome;
use std::ffi::OsStr;
use std::time::{Duration, Instant};

pub(super) fn outcome_traced(
    outcome: &Outcome,
    start_failed: Option<Instant>,
    program: &OsStr,
    quiet: Option<Duration>,
    limit: Duration,
) -> Traced {
    let (code, why) = match outcome {
        Outcome::Exited { code } => (Some(*code), String::new()),
        Outcome::NotLaunched => (None, "Jin was told to stop before it started".to_string()),
        Outcome::Told => (None, "Jin was told to stop".to_string()),
        Outcome::Hung if quiet.is_some() => (None, format!("it wrote nothing for {} s", quiet.unwrap_or_default().as_secs())),
        Outcome::Hung => (None, "it stopped answering".to_string()),
        Outcome::OverLimit => (None, format!("it passed its {} s deadline", limit.as_secs())),
        Outcome::KilledByOther { signal } => (None, format!("signal {signal}")),
        Outcome::NotInstalled => (None, format!("{} is not installed", program.to_string_lossy())),
        Outcome::CouldNotStart { reason } => (None, format!("{} could not start: {reason}", program.to_string_lossy())),
        Outcome::CouldNotFinish { reason, .. } => (None, format!("{} could not finish: {reason}", program.to_string_lossy())),
    };
    let (told, refused) = stop_flags::stop_flags(outcome);
    Traced {
        code, why, told, refused,
        signal: match outcome {
            Outcome::KilledByOther { signal } => Some(*signal),
            _ => None,
        },
        not_installed: matches!(outcome, Outcome::NotInstalled),
        fault: start_failed.and_then(|met| start_fault::start_fault(outcome, met)),
        unfinished: unfinished::unfinished(outcome),
        over_limit: matches!(outcome, Outcome::OverLimit),
        quiet: quiet.is_some() && matches!(outcome, Outcome::Hung),
        ..Default::default()
    }
}
