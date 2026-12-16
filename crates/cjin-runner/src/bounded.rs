//! An untraced command (a build, a listing, a package description) that ends by the invocation's one deadline.
use std::io::Read;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

/// What an untraced command left: its exit (None when it was stopped at its limit), its standard output and error,
/// and the limit it had.
pub struct Ended {
    pub status: Option<ExitStatus>,
    pub stdout: String,
    pub stderr: String,
    pub limit: Duration,
    /// Whether the invocation's bound, not the build limit, stopped it.
    pub bounded: bool,
}

impl Ended {
    /// Its standard output when it succeeded, else Err naming `what`, why it ended and its last lines; `4:` when the
    /// invocation's bound stopped it, as nothing can be done in the time left.
    pub fn output(self, what: &str) -> Result<String, String> {
        match self.status {
            Some(status) if status.success() => Ok(self.stdout),
            Some(status) => {
                let text = format!("{}\n{}", self.stdout, self.stderr);
                let tail: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).rev().take(15).collect();
                Err(format!("{what} exited with {status}:\n{}", tail.into_iter().rev().collect::<Vec<_>>().join("\n")))
            }
            None if self.bounded => Err(format!(
                "4:{what} was stopped at the bound --within gave this invocation, with every process it started. Give a \
                 larger --within, or none."
            )),
            None => Err(format!("{what} was stopped after {} s", self.limit.as_secs())),
        }
    }
}

/// Runs `command` (its standard input closed, its output read) until it ends or the limit a build starting now has
/// (`build_limit`: the build limit, or the time left of the invocation's bound) passes, when it is stopped with every
/// process it started (`stop_tree`).
pub fn run_bounded(command: &mut Command) -> Result<Ended, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let mut child = own_group(command).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    let mut out = child.stdout.take().ok_or("no standard output")?;
    let mut err = child.stderr.take().ok_or("no standard error")?;
    let reader = std::thread::spawn(move || {
        let mut text = Vec::new();
        let _ = out.read_to_end(&mut text);
        text
    });
    let errors = std::thread::spawn(move || {
        let mut text = Vec::new();
        let _ = err.read_to_end(&mut text);
        text
    });
    let (limit, bounded) = crate::build_limit();
    let status = wait_bounded(&mut child, limit)?;
    let stdout = String::from_utf8_lossy(&reader.join().unwrap_or_default()).into_owned();
    let stderr = String::from_utf8_lossy(&errors.join().unwrap_or_default()).into_owned();
    Ok(Ended { status, stdout, stderr, limit, bounded })
}

/// Waits for `child` up to `limit`; then stops it with every process it started (`stop_tree`; the child was started in
/// a group of its own, `own_group`). None when it was stopped.
pub fn wait_bounded(child: &mut Child, limit: Duration) -> Result<Option<ExitStatus>, String> {
    let end = Instant::now() + limit;
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return Ok(Some(status));
        }
        if Instant::now() >= end {
            stop_tree(child);
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// `command`, set to start in a process group of its own, so that `stop_tree` reaches every process it starts.
pub fn own_group(command: &mut Command) -> &mut Command {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    command
}

/// Stops `child` and every process of its group (started with `own_group`), then reaps it: a grandchild still
/// holding its output open cannot outlive the bound.
pub fn stop_tree(child: &mut Child) {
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
