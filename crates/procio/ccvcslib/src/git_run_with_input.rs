//! The one git spawn of the crate: `git <args>` in a directory, bounded, both pipes drained, stdin given or closed.

use super::git_reply::GitReply;
use super::{git_env_removes, wait_bounded, GitEnvPolicy};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{ChildStdin, Command, Stdio};
use std::thread::JoinHandle;
use std::time::Duration;

/// How long a git call may stay stuck (waiting on something, not ready to run, using no CPU) before it is
/// taken as hung and killed. A tool call waits on these, and a hung git must not hold it indefinitely (the
/// fork bounds the git calls these reproduce at 5 to 60 s of wall time, by call; 10 s of no progress is a hung git,
/// and leaves room for a kernel wait under extreme load).
const GIT_STALL: Duration = Duration::from_secs(10);

/// Bound on a git call that keeps working: generous, since a starved machine (a test run reniced under a
/// full load) can stretch a 30 ms `rev-parse` to seconds, yet a git spinning in a loop still ends.
const GIT_CAP: Duration = Duration::from_secs(60);

/// Runs `git <args>` in `cwd` with the variables `policy` names removed from the inherited environment and
/// `LC_ALL=C` set, so stderr reads in English. Stdin is closed when `input` is None; otherwise `input` is written
/// to it on a thread of its own and the pipe closed after it, a write error ignored (git's exit decides the reply).
/// Stdout and stderr are each read on a thread, so a chatty git cannot fill either pipe and stall while this thread
/// waits for its exit. Unavailable when git cannot be spawned, a pipe cannot be read, or `wait_bounded` gives up on
/// it (stuck `GIT_STALL`, or running past `GIT_CAP`; it is then killed).
pub(crate) fn git_run_with_input(cwd: &Path, args: &[&str], policy: GitEnvPolicy, input: Option<&[u8]>) -> GitReply {
    let mut command = Command::new("git");
    command
        .args(args)
        .current_dir(cwd)
        .env("LC_ALL", "C")
        .stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (name, _) in std::env::vars_os() {
        if let Some(text) = name.to_str() {
            if git_env_removes(policy, text) {
                command.env_remove(&name);
            }
        }
    }
    let Ok(mut child) = command.spawn() else {
        return GitReply::Unavailable;
    };
    let (Some(stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
        return GitReply::Unavailable;
    };
    let feeder = child.stdin.take().zip(input).map(|(stdin, bytes)| feed(stdin, bytes.to_vec()));
    let (stdout, stderr) = (drain(stdout), drain(stderr));
    let status = wait_bounded(&mut child, GIT_STALL, GIT_CAP);
    if let Some(feeder) = feeder {
        // Its write result is not read: a git that stopped reading has an exit that says why.
        let _ = feeder.join();
    }
    let Some(status) = status else {
        // Said on stderr, labelled with this crate, since the caller only sees the reply as Unavailable.
        eprintln!(
            "[ccvcslib] git {} in {} was stopped: stuck for {} s or running for {} s.",
            args.join(" "),
            cwd.display(),
            GIT_STALL.as_secs(),
            GIT_CAP.as_secs()
        );
        return GitReply::Unavailable;
    };
    let (Some(stdout), Some(stderr)) = (joined(stdout), joined(stderr)) else {
        return GitReply::Unavailable;
    };
    if status.success() {
        return GitReply::Ok(stdout);
    }
    GitReply::Exit { status: status.code(), stderr: String::from_utf8_lossy(&stderr).into_owned() }
}

/// Writes `bytes` to `stdin` on a thread of its own, then drops it, which closes the pipe and ends git's input.
fn feed(mut stdin: ChildStdin, bytes: Vec<u8>) -> JoinHandle<std::io::Result<()>> {
    std::thread::spawn(move || stdin.write_all(&bytes))
}

/// Reads `pipe` to its end on a thread of its own.
fn drain(mut pipe: impl Read + Send + 'static) -> JoinHandle<std::io::Result<Vec<u8>>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        pipe.read_to_end(&mut bytes).map(|_| bytes)
    })
}

/// The bytes a `drain` thread read, or None when it panicked or the read failed.
fn joined(reader: JoinHandle<std::io::Result<Vec<u8>>>) -> Option<Vec<u8>> {
    reader.join().ok()?.ok()
}
