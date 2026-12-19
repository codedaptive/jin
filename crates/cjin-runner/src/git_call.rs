use crate::{git_answer::git_answer, git_fault::git_fault, git_until::git_until, GitRun, Pipes, WaitEnd};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const GIT_DEADLINE: Duration = Duration::from_secs(60);

pub fn git_call(top: &Path, args: &[&str], input: Option<Vec<u8>>) -> Result<GitRun, String> {
    let told = || crate::told_to_stop(&format!("git {}", args.join(" ")));
    if crate::stop_requested() {
        return Err(told());
    }
    let (until, by_bound) = git_until(Instant::now(), GIT_DEADLINE, crate::deadline());
    if by_bound && until <= Instant::now() {
        return git_answer(args, Ok(WaitEnd::Deadline), GIT_DEADLINE, true, false)
            .map(|status| GitRun { status, stdout: Vec::new(), stderr: Vec::new() });
    }
    let mut command = Command::new("git");
    let stdin = if input.is_some() { Stdio::piped() } else { Stdio::null() };
    command.arg("-C").arg(top).args(args).stdin(stdin).stdout(Stdio::piped()).stderr(Stdio::piped());
    let (mut child, mut family) = crate::held_spawn(&mut command).map_err(|e| git_fault(args, &format!("could not start: {e}")))?;
    let pipes = Pipes::take(&mut child);
    let writer = child.stdin.take().zip(input).map(|(mut stdin, bytes)| {
        std::thread::spawn(move || {
            let _ = stdin.write_all(&bytes);
        })
    });
    let end = family.wait(&mut child, Some(until));
    let status = git_answer(args, end, GIT_DEADLINE, by_bound, crate::stop_requested())?;
    if let Some(writer) = writer {
        let mut grace = Instant::now() + procio::PIPE_GRACE;
        if let Some(bound) = crate::deadline() {
            grace = grace.min(bound);
        }
        while !writer.is_finished() && !crate::stop_requested() && Instant::now() < grace {
            std::thread::sleep(Duration::from_millis(10));
        }
        if writer.is_finished() {
            let _ = writer.join();
        }
    }
    let drained = pipes.drain();
    if drained.held {
        crate::held_open_by("git", &drained.holders);
    }
    if crate::stop_requested() {
        return Err(told());
    }
    Ok(GitRun { status, stdout: drained.stdout, stderr: drained.stderr })
}
