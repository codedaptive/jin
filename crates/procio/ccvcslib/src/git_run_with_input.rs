//! The one git spawn of the crate: `git <args>` in a directory, bounded or not, both pipes drained, stdin given or
//! closed.

use super::git_env_sets::git_env_sets;
use super::git_limit::GitLimit;
use super::git_limit_bounds::git_limit_bounds;
use super::git_reply::GitReply;
use super::{git_env_removes, wait_bounded, GitEnvPolicy};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{ChildStdin, Command, Stdio};
use std::thread::JoinHandle;

/// Runs `git <args>` in `cwd` with the variables `policy` names removed from the inherited environment and then
/// `git_env_sets`' pairs set. The pairs are set after the removal: a command keeps the last write per name, and
/// under Hook the removal takes every inherited `GIT_*` name, so a pair set before it would be erased. Stdin is
/// closed when `input` is None; otherwise `input` is written to it on a thread of its own and the pipe closed after
/// it, a write error ignored (git's exit decides the reply). Stdout and stderr are each read on a thread, so a chatty
/// git cannot fill either pipe and stall while this thread waits for its exit. `limit` sets the wait: Bounded is
/// `wait_bounded` with `git_limit_bounds`' stall and cap, Unlimited waits until git exits. Unavailable when git
/// cannot be spawned, a pipe cannot be read, the wait fails, or (Bounded only) `wait_bounded` gives up on it (it is
/// then killed).
pub(crate) fn git_run_with_input(
    cwd: &Path,
    args: &[&str],
    policy: GitEnvPolicy,
    input: Option<&[u8]>,
    limit: GitLimit,
) -> GitReply {
    let mut command = Command::new("git");
    command
        .args(args)
        .current_dir(cwd)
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
    command.envs(git_env_sets(policy));
    let Ok(mut child) = command.spawn() else {
        return GitReply::Unavailable;
    };
    let (Some(stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
        return GitReply::Unavailable;
    };
    let feeder = child.stdin.take().zip(input).map(|(stdin, bytes)| feed(stdin, bytes.to_vec()));
    let (stdout, stderr) = (drain(stdout), drain(stderr));
    let bounds = git_limit_bounds(limit);
    let status = match bounds {
        Some((stall, cap)) => wait_bounded(&mut child, stall, cap),
        None => child.wait().ok(),
    };
    if let Some(feeder) = feeder {
        // Its write result is not read: a git that stopped reading has an exit that says why.
        let _ = feeder.join();
    }
    let Some(status) = status else {
        // Said on stderr, labelled with this crate, since the caller only sees the reply as Unavailable. Only a
        // bounded wait stops git; a failed unlimited wait has nothing to name.
        if let Some((stall, cap)) = bounds {
            eprintln!(
                "[ccvcslib] git {} in {} was stopped: stuck for {} s or running for {} s.",
                args.join(" "),
                cwd.display(),
                stall.as_secs(),
                cap.as_secs()
            );
        }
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
