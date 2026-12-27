use crate::Waited;
use std::time::{Duration, Instant};

pub(crate) fn watch_on(
    child: &mut impl crate::wait_stoppable::Waitable,
    limit: Duration,
    quiet: Option<(&crate::Watch, Duration)>,
) -> Result<crate::Waited, String> {
    let end = Instant::now() + limit;
    let mut next_look = Instant::now();
    let mut told = procio::ToldStop::default();
    let mut reaped = false;
    let waited = loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                reaped = true;
                break Ok(observed_exit(end, status, told.sent()));
            }
            Ok(None) => {}
            Err(e) => break crate::failed_watch::failed_watch(
                end, crate::deadline(), crate::stop_requested_at(), e.to_string(), Instant::now(),
            ),
        }
        if told.due(|| child.term()) {
            break Ok(Waited::Told);
        }
        if Instant::now() >= end {
            break Ok(Waited::Limit);
        }
        if quiet.is_some_and(|(watch, most)| watch.quiet() >= most) {
            break Ok(Waited::Quiet);
        }
        if Instant::now() >= next_look {
            child.look();
            next_look = Instant::now() + Duration::from_millis(250);
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    finish_watch(child, end, reaped, told.sent(), !matches!(waited, Ok(Waited::Exited(_))));
    waited
}

fn finish_watch(
    child: &mut impl crate::wait_stoppable::Waitable,
    end: Instant, reaped: bool, told: bool, cut: bool,
) {
    let stop_at = crate::stop_requested_at();
    let now = Instant::now();
    let (_, stop_first) = procio::first_reached(Some(end), crate::deadline(), stop_at, now);
    if !reaped {
        child.stop_tree();
    } else if cut || told {
        child.end_family();
    }
    if cut && procio::ended_by_jin(stop_at.is_some_and(|at| at <= now), !stop_first) {
        crate::note_run_end();
    }
}

fn observed_exit(end: Instant, status: std::process::ExitStatus, told: bool) -> Waited {
    let (reached, _) = procio::first_reached(
        Some(end), crate::deadline(), crate::stop_requested_at(), Instant::now(),
    );
    match reached {
        Some(procio::StopCause::OverLimit) => Waited::Limit,
        Some(procio::StopCause::Bound) => Waited::Bound,
        _ if told && status.code().is_none() => Waited::Told,
        _ => Waited::Exited(status),
    }
}

#[cfg(test)]
#[path = "watch_on_tests.rs"]
mod tests;
