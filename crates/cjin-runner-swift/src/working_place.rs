use cjin_runner::{RunFault, RunFolder, git_call, sweep_dead};
use std::{path::{Path, PathBuf}, sync::OnceLock};

pub(crate) fn working_place(top: &Path, state: &Path, fallback: &OnceLock<String>) -> Result<RunFolder, RunFault> {
    let git_error = match git_parent(top).and_then(|parent| make(&parent, "").map_err(RunFault::Failed)) {
        Ok(folder) => return Ok(folder),
        Err(RunFault::Failed(error)) => error,
        Err(stop) => return Err(stop),
    };
    let build_error = match under_build(top) {
        Ok(folder) => return Ok(folder),
        Err(RunFault::Failed(error)) => error,
        Err(stop) => return Err(stop),
    };
    let folder = make(&state.join("work"), "").map_err(|e| format!("4:{e}"))?;
    fallback.get_or_init(|| format!("Swift builds use Jin's state folder: {git_error}; {build_error}."));
    Ok(folder)
}

fn git_parent(top: &Path) -> Result<PathBuf, RunFault> {
    let git = git_call(top, &["rev-parse", "--git-dir"], None)?;
    let dir = std::str::from_utf8(&git.stdout).map_err(|e| e.to_string())?.trim_end_matches(['\r', '\n']);
    if !git.status.success() || dir.is_empty() {
        return Err(RunFault::Failed("git could not locate the checkout's git directory".into()));
    }
    Ok(top.join(dir).join("ccjin"))
}

fn make(parent: &Path, prefix: &str) -> Result<RunFolder, String> {
    if parent.is_symlink() { return Err(format!("{} is a link", parent.display())); }
    sweep_dead(parent, prefix);
    RunFolder::make(parent, prefix).map_err(|e| format!("{}: {e}", parent.display()))
}

fn under_build(top: &Path) -> Result<RunFolder, RunFault> {
    let parent = top.join(".build");
    if parent.is_symlink() { return Err(RunFault::Failed(".build is a link".into())); }
    let ignored = |path: &str| git_call(top, &["check-ignore", "-q", "--", path], None).map(|git| git.status.success());
    if !ignored(".build/ccjin-0-0-0/")? || !ignored(".build/ccjin-0-0-0.cjin-lock")? {
        return Err(RunFault::Failed("git does not ignore .build/ccjin-*".into()));
    }
    let folder = make(&parent, "ccjin-")?;
    let relative = folder.path().strip_prefix(top).map_err(|e| e.to_string())?;
    let run_ignored = ignored(&format!("{}/", relative.display()))? && ignored(&format!("{}.cjin-lock", relative.display()))?;
    eligible(parent.is_symlink(), folder.path().is_symlink(), run_ignored)?;
    Ok(folder)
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
