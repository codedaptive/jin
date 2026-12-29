use std::process::{Child, ExitStatus};
use std::time::Instant;
use crate::wait_stoppable::{Waitable, Watched};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Waited {
    Exited(ExitStatus),
    Limit,
    Told,
    Bound,
}

pub fn wait_watched(
    child: &mut Child, family: &mut crate::Family, end: Instant,
) -> Result<Waited, String> {
    let waited = crate::watch_on::watch_on(
        &mut Watched { child, family }, end, crate::deadline(), crate::stop_requested_at,
        |told, child| told.due(|| child.term()),
    )?;
    if waited == Waited::Told {
        crate::note_run_end();
    }
    Ok(waited)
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
