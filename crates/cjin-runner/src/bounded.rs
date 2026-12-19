use std::process::{Child, Command, ExitStatus};
use std::time::{Duration, Instant};

pub fn wait_bounded(child: &mut Child, family: &mut crate::Family, limit: Duration) -> Result<Option<ExitStatus>, String> {
    Ok(match wait_watched(child, family, limit, None)? {
        Waited::Exited(status) => Some(status),
        Waited::Limit | Waited::Quiet => None,
    })
}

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
}

pub fn wait_watched(child: &mut Child, family: &mut crate::Family, limit: Duration, quiet: Option<(&Watch, Duration)>) -> Result<Waited, String> {
    let end = Instant::now() + limit;
    let mut next_look = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return Ok(Waited::Exited(status));
        }
        if Instant::now() >= end {
            family.stop(child);
            return Ok(Waited::Limit);
        }
        if quiet.is_some_and(|(watch, most)| watch.quiet() >= most) {
            family.stop(child);
            return Ok(Waited::Quiet);
        }
        if Instant::now() >= next_look {
            family.look(child.id());
            next_look = Instant::now() + Duration::from_millis(250);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

pub fn own_group(command: &mut Command) -> &mut Command {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    command
}

pub fn stop_tree(child: &mut Child) {
    crate::Family::default().stop(child);
}
