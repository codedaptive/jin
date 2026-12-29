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
    let mut next_look = Instant::now();
    let mut told = ToldStop::default();
    let mut at = None;
    loop {
        let answer = child.try_wait();
        at = at.or_else(&stop_at);
        let seen = Instant::now();
        let status = match answer {
            Ok(status) => status,
            Err(error) => {
                child.stop_tree();
                return crate::failed_watch::failed_watch(end, bound, at, error.to_string(), seen);
            }
        };
        let (reached, stop_first) = procio::first_reached(Some(end), bound, at, seen);
        if let Some(waited) = finish_watch(child, reached, status, told.sent()) {
            return Ok(waited);
        }
        if stop_first && grace_over(&mut told, child) {
            child.stop_tree();
            return Ok(Waited::Told);
        }
        if seen >= next_look {
            child.look();
            next_look = Instant::now() + Duration::from_millis(250);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn finish_watch(
    child: &mut impl Waitable, reached: Option<StopCause>, status: Option<std::process::ExitStatus>, told: bool,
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
    } else if told || !matches!(waited, Waited::Exited(_)) {
        child.end_family();
    }
    Some(waited)
}

#[cfg(test)]
#[path = "watch_on_tests.rs"]
mod tests;
