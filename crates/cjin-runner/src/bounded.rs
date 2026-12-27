use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct Watch(std::sync::Arc<std::sync::Mutex<Instant>>);

impl Default for Watch {
    fn default() -> Self {
        Self(std::sync::Arc::new(std::sync::Mutex::new(Instant::now())))
    }
}

impl Watch {
    fn quiet(&self) -> Duration {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).elapsed()
    }

    pub(crate) fn heard(&self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Waited {
    Exited(ExitStatus),
    Limit,
    Quiet,
    Told,
    Bound,
}

pub fn wait_watched(
    child: &mut Child, family: &mut crate::Family, limit: Duration, quiet: Option<(&Watch, Duration)>,
) -> Result<Waited, String> {
    let end = Instant::now() + limit;
    let mut next_look = Instant::now();
    let mut told = procio::ToldStop::default();
    let waited = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(if told.sent() && status.code().is_none() { Waited::Told } else { Waited::Exited(status) }),
            Ok(None) => {}
            Err(e) => {
                let seen = Instant::now();
                let requested = crate::stop_requested();
                let bound = !requested && crate::deadline().is_some_and(|deadline| seen >= deadline);
                break match procio::failed_wait(
                    bound.then_some(procio::StopCause::Bound), requested, e.to_string(), seen,
                ) {
                    procio::Outcome::CouldNotFinish { reason, .. } => Err(reason),
                    _ if bound => Ok(Waited::Bound),
                    _ => Ok(Waited::Told),
                };
            }
        }
        if told.due(|| term_family(child, family)) {
            break Ok(Waited::Told);
        }
        if Instant::now() >= end {
            break Ok(Waited::Limit);
        }
        if quiet.is_some_and(|(watch, most)| watch.quiet() >= most) {
            break Ok(Waited::Quiet);
        }
        if Instant::now() >= next_look {
            family.look(child.id());
            next_look = Instant::now() + Duration::from_millis(250);
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let cut = !matches!(waited, Ok(Waited::Exited(_)));
    let requested = crate::stop_requested();
    if cut {
        family.stop(child);
    } else if told.sent() {
        family.end(child.id());
    }
    if cut && requested {
        crate::note_run_end();
    }
    waited
}

pub(crate) fn term_family(child: &Child, family: &mut crate::Family) {
    #[cfg(unix)]
    {
        family.term(child.id());
        if let Ok(pid) = libc::pid_t::try_from(child.id()) {
            // SAFETY: kill only sends a signal; a negative pid names the child's own process group.
            unsafe {
                libc::kill(-pid, libc::SIGTERM);
            }
        }
    }
    #[cfg(not(unix))]
    let _ = (child, family);
}
