use std::process::{Child, Command, ExitStatus};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waited {
    Exited(ExitStatus),
    Limit,
    Quiet,
    Told,
}

pub fn wait_watched(child: &mut Child, limit: Duration, quiet: Option<(&Watch, Duration)>) -> Result<Waited, String> {
    let end = Instant::now() + limit;
    let mut family = crate::Family::default();
    let mut next_look = Instant::now();
    let mut told = procio::ToldStop::default();
    let waited = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            family.root = crate::RootBirth::Gone;
            break if told.sent() { Waited::Told } else { Waited::Exited(status) };
        }
        if told.due(|| term_family(child, &mut family)) {
            break Waited::Told;
        }
        if Instant::now() >= end {
            break Waited::Limit;
        }
        if quiet.is_some_and(|(watch, most)| watch.quiet() >= most) {
            break Waited::Quiet;
        }
        if Instant::now() >= next_look {
            family.look(child.id());
            next_look = Instant::now() + Duration::from_millis(250);
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let ended_after_stop = crate::stop_requested();
    if !matches!(waited, Waited::Exited(_)) {
        stop_family(child, &mut family);
    }
    if ended_after_stop {
        crate::note_run_end();
    }
    Ok(waited)
}

pub fn own_group(command: &mut Command) -> &mut Command {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    command
}

pub fn stop_tree(child: &mut Child) {
    stop_family(child, &mut crate::Family::default());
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

fn stop_family(child: &mut Child, family: &mut crate::Family) {
    if matches!(child.try_wait(), Ok(Some(_))) {
        family.root = crate::RootBirth::Gone;
    }
    #[cfg(unix)]
    family.end(child.id());
    #[cfg(unix)]
    if let Ok(pid) = libc::pid_t::try_from(child.id()) {
        // SAFETY: kill only sends a signal; a negative pid names the child's own process group.
        unsafe {
            libc::kill(-pid, libc::SIGKILL);
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}
