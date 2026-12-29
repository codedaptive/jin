use crate::{wait_stoppable::Waitable, Waited};
use procio::{StopCause, ToldStop};
use std::time::{Duration, Instant};

pub(crate) fn watch_on<W: Waitable>(
    child: &mut W,
    end: Instant,
    bound: Option<Instant>,
    stop_at: impl Fn() -> Option<Instant>,
    grace_over: impl Fn(&mut ToldStop, &mut W) -> bool,
) -> Result<Waited, String> {
    let mut next_look = child.now();
    let mut told = ToldStop::default();
    let mut at = None;
    let cutoff = bound.map_or(end, |b| b.min(end));
    loop {
        let answer = child.try_wait();
        at = at.or_else(&stop_at);
        let seen = child.now();
        let status = match answer {
            Ok(status) => status,
            Err(error) => {
                child.stop_tree();
                return crate::failed_watch::failed_watch(end, bound, at, error.to_string(), seen);
            }
        };
        let (reached, stop_first) = procio::first_reached(Some(end), bound, at, seen);
        if let Some(waited) = finish_watch(child, reached, status, told.sent(), at.filter(|_| stop_first), cutoff) {
            return Ok(waited);
        }
        if stop_first && (seen >= cutoff || grace_over(&mut told, child)) {
            child.stop_tree();
            return Ok(Waited::Told);
        }
        if seen >= next_look {
            child.look();
            next_look = child.now() + Duration::from_millis(250);
        }
        child.pause(Duration::from_millis(10));
    }
}

fn finish_watch(
    child: &mut impl Waitable, reached: Option<StopCause>, status: Option<std::process::ExitStatus>,
    told: bool, onset: Option<Instant>, cutoff: Instant,
) -> Option<Waited> {
    let waited = match (reached, status) {
        (Some(StopCause::OverLimit), _) => Waited::Limit,
        (Some(StopCause::Bound), _) => Waited::Bound,
        (_, Some(status)) if told && status.code().is_none() => Waited::Told,
        (_, Some(status)) => Waited::Exited(status),
        _ => return None,
    };
    if status.is_none() {
        child.stop_tree();
    } else if onset.is_some() {
        child.finish_stopped(onset, Some(cutoff), told);
    } else {
        child.end_family();
    }
    Some(waited)
}

#[cfg(test)]
#[path = "watch_on_tests.rs"]
mod tests;
