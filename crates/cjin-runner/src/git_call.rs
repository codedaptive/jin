use crate::{git_answer::git_answer, git_fault::git_fault, git_until::git_until, GitRun, Pipes, WaitEnd};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const GIT_DEADLINE: Duration = Duration::from_secs(60);

fn clear_git_overrides(command: &mut Command) {
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_CEILING_DIRECTORIES",
        "GIT_DISCOVERY_ACROSS_FILESYSTEM",
        "GIT_NAMESPACE",
        "GIT_PREFIX",
        "GIT_LITERAL_PATHSPECS",
        "GIT_GLOB_PATHSPECS",
        "GIT_NOGLOB_PATHSPECS",
        "GIT_ICASE_PATHSPECS",
    ] {
        command.env_remove(name);
    }
    for (name, _) in std::env::vars_os() {
        #[cfg(windows)]
        let name = name.to_ascii_uppercase();
        if name.as_encoded_bytes().starts_with(b"GIT_CONFIG") {
            command.env_remove(name);
        }
    }
}

pub fn git_call(top: &Path, args: &[&str], input: Option<Vec<u8>>) -> Result<GitRun, String> {
    let told = || crate::told_to_stop(&format!("git {}", crate::git_args::git_args(args)));
    if crate::stop_requested() {
        return Err(told());
    }
    let (until, by_bound) = git_until(Instant::now(), GIT_DEADLINE, crate::deadline());
    if by_bound && until <= Instant::now() {
        return git_answer(args, Ok(WaitEnd::Deadline), GIT_DEADLINE, true, false)
            .map(|status| GitRun { status, stdout: Vec::new(), stderr: Vec::new() });
    }
    let mut git = procio::Cmd::new("git");
    git.args = ["-C".into(), top.into()].into_iter().chain(args.iter().map(Into::into)).collect();
    let mut command = procio::command_for(&git, None, &[], false);
    clear_git_overrides(&mut command);
    command.env("LC_ALL", "C").env("GIT_TERMINAL_PROMPT", "0").env("GIT_NO_LAZY_FETCH", "1");
    let stdin = if input.is_some() { Stdio::piped() } else { Stdio::null() };
    command.stdin(stdin).stdout(Stdio::piped()).stderr(Stdio::piped());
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
        while !writer.is_finished() && Instant::now() < grace {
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
