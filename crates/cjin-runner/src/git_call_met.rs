use crate::{git_answer::git_answer, git_fault::git_fault, git_until::git_until, GitRun, Pipes, StepFault, StopKind};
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
    let kept = ["GIT_CONFIG_GLOBAL", "GIT_CONFIG_SYSTEM", "GIT_CONFIG_NOSYSTEM"].map(str::as_bytes);
    for (name, _) in std::env::vars_os() {
        #[cfg(windows)]
        let name = name.to_ascii_uppercase();
        if name.as_encoded_bytes().starts_with(b"GIT_CONFIG") && !kept.contains(&name.as_encoded_bytes()) {
            command.env_remove(name);
        }
    }
}

pub fn git_call_met(top: &Path, args: &[&str], input: Option<Vec<u8>>) -> Result<(GitRun, Instant), StepFault> {
    let what = || format!("git {}", crate::git_args::git_args(args));
    let (until, by_bound) = git_until(Instant::now(), GIT_DEADLINE, crate::deadline());
    if let Some(kind) = crate::launch_refused() {
        return Err(crate::stopped_fault(kind, &what()).into());
    }
    let mut git = procio::Cmd::new("git");
    git.args = ["-C".into(), top.into()].into_iter().chain(args.iter().map(Into::into)).collect();
    let mut command = procio::command_for(&git, None, &[], false);
    clear_git_overrides(&mut command);
    command.env("LC_ALL", "C").env("GIT_TERMINAL_PROMPT", "0").env("GIT_NO_LAZY_FETCH", "1");
    let stdin = if input.is_some() { Stdio::piped() } else { Stdio::null() };
    command.stdin(stdin).stdout(Stdio::piped()).stderr(Stdio::piped());
    let (mut child, mut family) = crate::held_spawn(&mut command).map_err(|e| git_fault(args, Instant::now(), &format!("could not start: {e}")))?;
    let pipes = Pipes::take(&mut child);
    let writer = child.stdin.take().zip(input).map(|(mut stdin, bytes)| {
        std::thread::spawn(move || stdin.write_all(&bytes))
    });
    let end = family.wait_tied(&mut child, Some(until), crate::stop_tie::stop_tie(by_bound));
    let answered = Instant::now();
    let status = git_answer(args, answered, end, GIT_DEADLINE, by_bound, crate::run_ended_by(by_bound).unwrap_or(StopKind::Ended))?;
    let fed = crate::drain_fed(pipes, writer, status.success());
    if fed.drained.held {
        crate::held_open_by("git", &fed.drained.holders);
    }
    finish(args, answered, fed.all_read, GitRun { status, stdout: fed.drained.stdout, stderr: fed.drained.stderr })
}

fn finish(args: &[&str], answered: Instant, all_read: bool, run: GitRun) -> Result<(GitRun, Instant), StepFault> {
    if !all_read {
        return Err(git_fault(args, answered, "ended without reading all the input it was given").into());
    }
    Ok((run, answered))
}

#[cfg(test)]
#[path = "git_call_met_tests.rs"]
mod tests;
