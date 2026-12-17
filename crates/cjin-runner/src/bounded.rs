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
/// Once the invocation's bound has passed, nothing is started: the command ends at once as stopped by the bound.
pub fn run_bounded(command: &mut Command) -> Result<Ended, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let (limit, bounded) = crate::build_limit();
    if let Some(ended) = too_late() {
        return Ok(ended);
    }
    let mut child = own_group(command).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    let pipes = Pipes::take(&mut child);
    let status = wait_bounded(&mut child, limit)?;
    let (stdout, stderr) = pipes.finish();
    Ok(Ended { status, stdout: String::from_utf8_lossy(&stdout).into_owned(), stderr: String::from_utf8_lossy(&stderr).into_owned(), limit, bounded })
}

/// What a command left that was never started because the invocation's bound has passed: stopped by the bound; None
/// while there is time left.
pub(crate) fn too_late() -> Option<Ended> {
    let (limit, bounded) = crate::build_limit();
    (bounded && limit.is_zero()).then(|| Ended { status: None, stdout: String::new(), stderr: String::new(), limit, bounded })
}

/// The standard output and error of a child, read by threads of their own as it runs.
pub struct Pipes {
    read: Vec<(std::sync::Arc<std::sync::Mutex<Vec<u8>>>, std::thread::JoinHandle<()>)>,
}

impl Pipes {
    /// Starts reading `pipe`, a child's output and error merged into one, as the first of the two.
    pub fn merged(pipe: impl Read + Send + 'static) -> Pipes {
        Pipes { read: vec![reader(pipe)] }
    }

    /// Starts reading `child`'s standard output and error (each when piped).
    pub fn take(child: &mut Child) -> Pipes {
        let empty = || (std::sync::Arc::new(std::sync::Mutex::new(Vec::new())), std::thread::spawn(|| {}));
        let out = child.stdout.take().map_or_else(empty, reader);
        let err = child.stderr.take().map_or_else(empty, reader);
        Pipes { read: vec![out, err] }
    }

    /// Starts reading `child`'s standard output and error (each when piped), updating the returned `Watch` whenever a
    /// complete line satisfies `ends`.
    pub fn watched(child: &mut Child, ends: fn(&str) -> bool) -> (Pipes, Watch) {
        let watch = Watch(std::sync::Arc::new(std::sync::Mutex::new(Instant::now())));
        let empty = || (std::sync::Arc::new(std::sync::Mutex::new(Vec::new())), std::thread::spawn(|| {}));
        let out = child.stdout.take().map_or_else(empty, |pipe| watching(pipe, ends, watch.clone()));
        let err = child.stderr.take().map_or_else(empty, |pipe| watching(pipe, ends, watch.clone()));
        (Pipes { read: vec![out, err] }, watch)
    }


    /// What the child wrote to its standard output and error, once it has ended: read until both close, or for
    /// `PIPE_GRACE` at most, past the invocation's bound only by the moment a closed pipe takes to drain; a process it
    /// left holding them open is not waited for.
    pub fn finish(self) -> (Vec<u8>, Vec<u8>) {
        let now = Instant::now();
        let mut end = now + crate::PIPE_GRACE;
        if let Some(bound) = crate::deadline() {
            end = end.min(bound.max(now + Duration::from_millis(100)));
        }
        while self.read.iter().any(|(_, handle)| !handle.is_finished()) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(5));
        }
        let mut texts = self.read.into_iter().map(|(text, _)| std::mem::take(&mut *text.lock().unwrap_or_else(|e| e.into_inner())));
        (texts.next().unwrap_or_default(), texts.next().unwrap_or_default())
    }
}

/// Waits for `child` up to `limit`; then stops it with every process it started (`stop_family`; the child was started
/// in a group of its own, `own_group`). None when it was stopped. Every process it started is looked for as it runs, so
/// one that left the group, or whose parent ended, is stopped too (ruling 87).
pub fn wait_bounded(child: &mut Child, limit: Duration) -> Result<Option<ExitStatus>, String> {
    Ok(match wait_watched(child, limit, None)? {
        Waited::Exited(status) => Some(status),
        Waited::Limit | Waited::Quiet => None,
    })
}

/// Timestamp of the last watched event seen on a child's pipes.
#[derive(Clone)]
pub struct Watch(std::sync::Arc<std::sync::Mutex<Instant>>);

impl Watch {
    fn quiet(&self) -> Duration {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).elapsed()
    }

    fn heard(&self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
    }
}

/// How `wait_watched` ended: the child exited, hit its overall limit, or went quiet past its per-test limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waited {
    Exited(ExitStatus),
    Limit,
    Quiet,
}

/// Like `wait_bounded`, also stopping `child` and its family when `quiet` is set and no watched event has arrived for
/// that duration.
pub fn wait_watched(child: &mut Child, limit: Duration, quiet: Option<(&Watch, Duration)>) -> Result<Waited, String> {
    let end = Instant::now() + limit;
    let mut family = crate::Family::default();
    let mut next_look = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return Ok(Waited::Exited(status));
        }
        if Instant::now() >= end {
            stop_family(child, &mut family);
            return Ok(Waited::Limit);
        }
        if quiet.is_some_and(|(watch, most)| watch.quiet() >= most) {
            stop_family(child, &mut family);
            return Ok(Waited::Quiet);
        }
        if Instant::now() >= next_look {
            family.look(child.id());
            next_look = Instant::now() + Duration::from_millis(250);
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
    stop_family(child, &mut crate::Family::default());
}

/// `stop_tree`, ending as well every process of `family` and every one descended from the child now, whatever group
/// each is in (ruling 87).
fn stop_family(child: &mut Child, family: &mut crate::Family) {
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

/// A thread reading `pipe` to its end into the text it shares.
fn reader(mut pipe: impl Read + Send + 'static) -> (std::sync::Arc<std::sync::Mutex<Vec<u8>>>, std::thread::JoinHandle<()>) {
    let text = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let kept = text.clone();
    let handle = std::thread::spawn(move || {
        let mut chunk = [0u8; 8192];
        while let Ok(n) = pipe.read(&mut chunk) {
            if n == 0 {
                break;
            }
            kept.lock().unwrap_or_else(|e| e.into_inner()).extend_from_slice(&chunk[..n]);
        }
    });
    (text, handle)
}

fn watching(mut pipe: impl Read + Send + 'static, ends: fn(&str) -> bool, watch: Watch) -> (std::sync::Arc<std::sync::Mutex<Vec<u8>>>, std::thread::JoinHandle<()>) {
    let text = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let kept = text.clone();
    let handle = std::thread::spawn(move || {
        let mut chunk = [0u8; 8192];
        let mut line = Vec::new();
        while let Ok(n) = pipe.read(&mut chunk) {
            if n == 0 {
                break;
            }
            for &byte in &chunk[..n] {
                if byte != b'\n' {
                    line.push(byte);
                    continue;
                }
                if ends(&String::from_utf8_lossy(&line)) {
                    watch.heard();
                }
                line.clear();
            }
            kept.lock().unwrap_or_else(|e| e.into_inner()).extend_from_slice(&chunk[..n]);
        }
    });
    (text, handle)
}
