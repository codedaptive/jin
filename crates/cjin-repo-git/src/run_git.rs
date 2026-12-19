use crate::git_deadline::GIT_DEADLINE;
use crate::git_run::GitRun;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub(crate) fn run_git(dir: &Path, args: &[&str], input: Option<Vec<u8>>) -> Result<GitRun, String> {
    let told = || cjin_runner::told_to_stop(&format!("git {}", args.join(" ")));
    if cjin_runner::stop_requested() {
        return Err(told());
    }
    let mut command = Command::new("git");
    let stdin = if input.is_some() { Stdio::piped() } else { Stdio::null() };
    command.arg("-C").arg(dir).args(args).stdin(stdin).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cjin_runner::own_group(&mut command).spawn().map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    let pipes = cjin_runner::Pipes::take(&mut child);
    let writer = child.stdin.take().zip(input).map(|(mut stdin, bytes)| {
        std::thread::spawn(move || {
            let _ = stdin.write_all(&bytes);
        })
    });
    let (until, by_bound) = crate::git_until::git_until(Instant::now(), GIT_DEADLINE, cjin_runner::deadline());
    let end = cjin_runner::wait_stoppable(&mut child, Some(until));
    let status = crate::wait_answer::wait_answer(
        args, end, GIT_DEADLINE, by_bound, cjin_runner::stop_requested(),
    )?;
    if let Some(writer) = writer {
        let grace = cjin_runner::deadline().map_or(Instant::now() + procio::PIPE_GRACE, |bound| bound.min(Instant::now() + procio::PIPE_GRACE));
        while !writer.is_finished() && Instant::now() < grace {
            std::thread::sleep(Duration::from_millis(5));
        }
        if writer.is_finished() {
            let _ = writer.join();
        }
    }
    let (stdout, stderr) = crate::drain_git::drain_git(pipes);
    if cjin_runner::stop_requested() {
        return Err(told());
    }
    Ok(GitRun { status, stdout, stderr })
}
