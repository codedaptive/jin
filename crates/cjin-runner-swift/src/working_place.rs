use cjin_runner::{BoundFaults, GitRun, RunFault, RunFolder, StepFault, git_call_met, sweep_dead};
use std::{path::{Path, PathBuf}, sync::OnceLock, time::Instant};

pub(crate) fn working_place(
    top: &Path, state: &Path, fallback: &OnceLock<String>, faults: &BoundFaults,
) -> Result<RunFolder, StepFault> {
    let git_error = match git_parent(top).and_then(|parent| make(&parent, "").map_err(StepFault::from)) {
        Ok(folder) => return Ok(folder),
        Err(step) => fallback_reason(step, faults)?,
    };
    let build_error = match under_build(top) {
        Ok(folder) => return Ok(folder),
        Err(step) => fallback_reason(step, faults)?,
    };
    let folder = make(&state.join("work"), "").map_err(|cause| cjin_runner::MetFault {
        fault: cjin_cases::ToolFault::internal(), cause, met: std::time::Instant::now(),
    })?;
    fallback.get_or_init(|| format!("Swift builds use Jin's state folder: {git_error}; {build_error}."));
    Ok(folder)
}

fn fallback_reason(step: StepFault, faults: &BoundFaults) -> Result<String, StepFault> {
    match step {
        StepFault::Tool(met) => {
            faults.record("\0git", met.clone());
            Ok(met.cause)
        }
        StepFault::Run(RunFault::Failed(error)) => Ok(error),
        stop => Err(stop),
    }
}

fn git_parent(top: &Path) -> Result<PathBuf, StepFault> {
    let args = ["rev-parse", "--git-dir"];
    let (git, met) = git_call_met(top, &args, None)?;
    if !git.status.success() {
        return Err(cjin_runner::exit_fault(&args, &git, met).into());
    }
    let dir = git_directory(&git.stdout, met)?;
    if dir.is_empty() {
        return Err(StepFault::from("git could not locate the checkout's git directory".to_owned()));
    }
    Ok(top.join(dir).join("ccjin"))
}

fn git_directory(stdout: &[u8], met: Instant) -> Result<&str, cjin_runner::MetFault> {
    std::str::from_utf8(stdout).map(|dir| dir.trim_end_matches(['\r', '\n'])).map_err(|_| cjin_runner::MetFault {
        met,
        fault: cjin_cases::ToolFault::internal(),
        cause: "git rev-parse --git-dir: the git directory is not UTF-8".into(),
    })
}

fn make(parent: &Path, prefix: &str) -> Result<RunFolder, String> {
    if parent.is_symlink() { return Err(format!("{} is a link", parent.display())); }
    sweep_dead(parent, prefix);
    RunFolder::make(parent, prefix).map_err(|e| format!("{}: {e}", parent.display()))
}

fn under_build(top: &Path) -> Result<RunFolder, StepFault> {
    let parent = top.join(".build");
    if parent.is_symlink() { return Err(StepFault::from(".build is a link".to_owned())); }
    let ignored = |path: &str| {
        let args = ["check-ignore", "-q", "--", path];
        let (run, answered) = git_call_met(top, &args, None)?;
        ignore_answer(&args, &run, answered)
    };
    if !ignored(".build/ccjin-0-0-0/")? || !ignored(".build/ccjin-0-0-0.cjin-lock")? {
        return Err(StepFault::from("git does not ignore .build/ccjin-*".to_owned()));
    }
    let folder = make(&parent, "ccjin-")?;
    let relative = folder.path().strip_prefix(top).map_err(|e| e.to_string())?;
    let run_ignored = ignored(&format!("{}/", relative.display()))? && ignored(&format!("{}.cjin-lock", relative.display()))?;
    eligible(parent.is_symlink(), folder.path().is_symlink(), run_ignored)?;
    Ok(folder)
}

fn ignore_answer(args: &[&str], run: &GitRun, answered: Instant) -> Result<bool, StepFault> {
    match run.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(cjin_runner::exit_fault(args, run, answered).into()),
    }
}

fn eligible(parent_link: bool, child_link: bool, ignored: bool) -> Result<(), String> {
    match (parent_link, child_link, ignored) {
        (true, _, _) | (_, true, _) => Err("the .build working path is a link".into()),
        (_, _, false) => Err("git does not ignore the .build working folder".into()),
        _ => Ok(()),
    }
}

#[cfg(test)]
#[path = "working_place_tests.rs"]
mod tests;
