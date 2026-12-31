use cjin_tracer::Traced;
use procio::Outcome;
use std::time::Duration;

pub(crate) fn ended(outcome: &Outcome, program: &str, limit: Duration, quiet: Option<Duration>) -> Traced {
    let (code, why) = match outcome {
        Outcome::Exited { code } => (Some(*code), String::new()),
        Outcome::Told => (None, "Jin was told to stop".to_string()),
        Outcome::Hung if quiet.is_some() => (None, format!("it wrote nothing for {} s", quiet.unwrap_or_default().as_secs())),
        Outcome::Hung => (None, "it stopped answering".to_string()),
        Outcome::OverLimit => (None, format!("it passed its {} s deadline", limit.as_secs())),
        Outcome::KilledByOther { signal } => (None, format!("signal {signal}")),
        Outcome::NotInstalled => (None, format!("{program} is not installed")),
        Outcome::CouldNotStart { reason } => (None, format!("{program} could not start: {reason}")),
    };
    Traced {
        code,
        why,
        not_installed: matches!(outcome, Outcome::NotInstalled),
        signal: match outcome {
            Outcome::KilledByOther { signal } => Some(*signal),
            _ => None,
        },
        told: matches!(outcome, Outcome::Told),
        over_limit: matches!(outcome, Outcome::OverLimit),
        quiet: quiet.is_some() && matches!(outcome, Outcome::Hung),
        ..Default::default()
    }
}
