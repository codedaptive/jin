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
    let waited = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(if told.sent() && status.code().is_none() { Waited::Told } else { Waited::Exited(status) }),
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
    let cut = !matches!(waited, Ok(Waited::Exited(_)));
    let requested = crate::stop_requested();
    if cut {
        child.stop_tree();
    } else if told.sent() {
        child.end_family();
    }
    if cut && requested {
        crate::note_run_end();
    }
    waited
}

#[cfg(test)]
#[path = "watch_on_tests.rs"]
mod tests;
