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
    pub(crate) fn quiet(&self) -> Duration {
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
    crate::watch_on::watch_on(&mut crate::wait_stoppable::Watched { child, family }, limit, quiet)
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
